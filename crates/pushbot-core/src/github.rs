use std::fmt;
use std::time::Duration;

use reqwest::{Client, StatusCode};
use serde::{Deserialize, Serialize};
use tracing::{debug, info};

use crate::error::{PushBotError, Result};

/// Default GitHub REST API base URL.
pub const DEFAULT_GITHUB_API_URL: &str = "https://api.github.com";

/// Metadata returned when verifying or creating a GitHub repository.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GitHubRepoInfo {
    pub full_name: String,
    pub clone_url: String,
    pub html_url: String,
    pub created: bool,
}

/// REST client for ensuring remote repositories exist on GitHub.
#[derive(Clone)]
pub struct GitHubClient {
    client: Client,
    base_url: String,
    token: String,
}

impl fmt::Debug for GitHubClient {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("GitHubClient")
            .field("base_url", &self.base_url)
            .field("token", &"[REDACTED]")
            .finish()
    }
}

#[derive(Deserialize)]
struct ApiRepoResponse {
    full_name: String,
    clone_url: String,
    html_url: String,
}

#[derive(Serialize)]
struct CreateRepoPayload<'a> {
    name: &'a str,
    description: &'a str,
    private: bool,
    auto_init: bool,
}

impl GitHubClient {
    /// Constructs a new GitHub API client using `rustls`.
    pub fn new(
        base_url: impl Into<String>,
        token: impl Into<String>,
        timeout: Duration,
    ) -> Result<Self> {
        let client = Client::builder()
            .timeout(timeout)
            .user_agent("PushBot/0.1")
            .build()
            .map_err(|err| PushBotError::GitHub(format!("failed to build HTTP client: {err}")))?;

        Ok(Self {
            client,
            base_url: base_url.into().trim_end_matches('/').to_string(),
            token: token.into(),
        })
    }

    /// Checks whether `{owner}/{repo}` exists on GitHub, creating it under the authenticated user if 404.
    pub async fn ensure_repo_exists(
        &self,
        owner: &str,
        repo: &str,
        description: &str,
        private: bool,
    ) -> Result<GitHubRepoInfo> {
        let get_url = format!("{}/repos/{owner}/{repo}", self.base_url);
        debug!(owner, repo, "Checking GitHub repository existence");

        let resp = self
            .client
            .get(&get_url)
            .bearer_auth(&self.token)
            .header("Accept", "application/vnd.github+json")
            .send()
            .await
            .map_err(|err| PushBotError::GitHub(format!("GET {get_url} failed: {err}")))?;

        if resp.status().is_success() {
            let parsed: ApiRepoResponse = resp
                .json()
                .await
                .map_err(|err| PushBotError::GitHub(format!("invalid GitHub repo JSON: {err}")))?;
            return Ok(GitHubRepoInfo {
                full_name: parsed.full_name,
                clone_url: parsed.clone_url,
                html_url: parsed.html_url,
                created: false,
            });
        }

        if resp.status() != StatusCode::NOT_FOUND {
            let status = resp.status();
            let body = resp.text().await.unwrap_or_default();
            return Err(PushBotError::GitHub(format!(
                "GitHub GET /repos/{owner}/{repo} returned {status}: {body}"
            )));
        }

        let create_url = format!("{}/user/repos", self.base_url);
        let payload = CreateRepoPayload {
            name: repo,
            description,
            private,
            auto_init: false,
        };
        let create_resp = self
            .client
            .post(&create_url)
            .bearer_auth(&self.token)
            .header("Accept", "application/vnd.github+json")
            .json(&payload)
            .send()
            .await
            .map_err(|err| PushBotError::GitHub(format!("POST {create_url} failed: {err}")))?;

        if !create_resp.status().is_success() {
            let status = create_resp.status();
            let body = create_resp.text().await.unwrap_or_default();
            return Err(PushBotError::GitHub(format!(
                "GitHub POST /user/repos returned {status}: {body}"
            )));
        }

        let parsed: ApiRepoResponse = create_resp.json().await.map_err(|err| {
            PushBotError::GitHub(format!("invalid GitHub create repo JSON: {err}"))
        })?;
        info!(repo = %parsed.full_name, "Created remote GitHub repository");
        Ok(GitHubRepoInfo {
            full_name: parsed.full_name,
            clone_url: parsed.clone_url,
            html_url: parsed.html_url,
            created: true,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpListener;

    async fn spawn_mock_github() -> String {
        let listener = TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind mock github");
        let addr = listener.local_addr().expect("addr");

        tokio::spawn(async move {
            loop {
                let Ok((mut stream, _)) = listener.accept().await else {
                    break;
                };
                tokio::spawn(async move {
                    let mut buf = vec![0u8; 8192];
                    let n = stream.read(&mut buf).await.unwrap_or(0);
                    let req = String::from_utf8_lossy(&buf[..n]);
                    let first_line = req.lines().next().unwrap_or("");

                    let (status, reason, body) = if first_line
                        .starts_with("GET /repos/leleo6/existing")
                    {
                        (
                            200,
                            "OK",
                            r#"{"full_name":"leleo6/existing","clone_url":"https://github.com/leleo6/existing.git","html_url":"https://github.com/leleo6/existing"}"#,
                        )
                    } else if first_line.starts_with("GET /repos/leleo6/new-repo") {
                        (404, "Not Found", r#"{"message":"Not Found"}"#)
                    } else if first_line.starts_with("POST /user/repos") {
                        (
                            201,
                            "Created",
                            r#"{"full_name":"leleo6/new-repo","clone_url":"https://github.com/leleo6/new-repo.git","html_url":"https://github.com/leleo6/new-repo"}"#,
                        )
                    } else {
                        (400, "Bad Request", r#"{"message":"Unexpected request"}"#)
                    };

                    let resp = format!(
                        "HTTP/1.1 {status} {reason}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                        body.len()
                    );
                    let _ = stream.write_all(resp.as_bytes()).await;
                    let _ = stream.shutdown().await;
                });
            }
        });

        format!("http://{addr}")
    }

    #[tokio::test]
    async fn ensures_existing_and_creates_missing_github_repo() {
        let base_url = spawn_mock_github().await;
        let client =
            GitHubClient::new(base_url, "test-token", Duration::from_secs(5)).expect("client");

        let existing = client
            .ensure_repo_exists("leleo6", "existing", "desc", false)
            .await
            .expect("existing repo");
        assert!(!existing.created);
        assert_eq!(existing.full_name, "leleo6/existing");

        let created = client
            .ensure_repo_exists("leleo6", "new-repo", "desc", false)
            .await
            .expect("create missing repo");
        assert!(created.created);
        assert_eq!(created.full_name, "leleo6/new-repo");
    }
}
