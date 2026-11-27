use std::collections::HashMap;
use std::fmt;
use std::sync::RwLock;

use keyring::Entry;
use serde::{Deserialize, Serialize};
use tracing::debug;

use crate::error::{PushBotError, Result};

const KEYRING_SERVICE_NAME: &str = "com.pushbot.app";

/// Supported secret identifiers persisted in the OS keyring.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SecretKey {
    /// Personal access token for GitHub API and HTTPS push authentication.
    GitHubToken,
    /// API key for FreeLLMAPI (or compatible chat completions endpoint).
    FreeLlmApiKey,
}

impl SecretKey {
    /// Returns the stable keyring entry key name.
    pub fn as_key_name(self) -> &'static str {
        match self {
            Self::GitHubToken => "github_token",
            Self::FreeLlmApiKey => "freellmapi_key",
        }
    }
}

/// Boolean presence summary exposed safely to the frontend without revealing secrets.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct SecretsStatus {
    pub has_github_token: bool,
    pub has_llm_api_key: bool,
}

/// Wrapper that redacts secret values in `Debug` output to prevent accidental log leaks.
#[derive(Clone, PartialEq, Eq)]
pub struct SecretValue(String);

impl SecretValue {
    /// Creates a new wrapped secret after validating it is non-empty.
    pub fn new(value: impl Into<String>) -> Result<Self> {
        let trimmed = value.into().trim().to_string();
        if trimmed.is_empty() {
            return Err(PushBotError::SecretStore(
                "secret value cannot be empty".to_string(),
            ));
        }
        Ok(Self(trimmed))
    }

    /// Exposes the raw secret string strictly for boundary calls (HTTP headers / askpass).
    pub fn expose(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for SecretValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SecretValue([REDACTED])")
    }
}

/// Abstraction over OS keyring storage so tests can swap an in-memory store.
pub trait SecretStore: Send + Sync {
    /// Stores or overwrites a secret.
    fn set_secret(&self, key: SecretKey, value: &str) -> Result<()>;

    /// Reads a secret if present.
    fn get_secret(&self, key: SecretKey) -> Result<Option<SecretValue>>;

    /// Deletes a secret if present (idempotent when already absent).
    fn delete_secret(&self, key: SecretKey) -> Result<()>;

    /// Returns whether a secret exists without returning its contents.
    fn has_secret(&self, key: SecretKey) -> Result<bool> {
        Ok(self.get_secret(key)?.is_some())
    }
}

/// Production secret store backed by the OS keyring (`keyring` crate).
#[derive(Debug, Clone)]
pub struct KeyringSecretStore {
    service_name: String,
}

impl Default for KeyringSecretStore {
    fn default() -> Self {
        Self::new(KEYRING_SERVICE_NAME)
    }
}

impl KeyringSecretStore {
    /// Creates a keyring store scoped to `service_name`.
    pub fn new(service_name: impl Into<String>) -> Self {
        Self {
            service_name: service_name.into(),
        }
    }

    fn entry(&self, key: SecretKey) -> Result<Entry> {
        Entry::new(&self.service_name, key.as_key_name())
            .map_err(|err| PushBotError::SecretStore(err.to_string()))
    }
}

impl SecretStore for KeyringSecretStore {
    fn set_secret(&self, key: SecretKey, value: &str) -> Result<()> {
        let validated = SecretValue::new(value)?;
        let entry = self.entry(key)?;
        entry
            .set_password(validated.expose())
            .map_err(|err| PushBotError::SecretStore(err.to_string()))?;
        debug!(secret = key.as_key_name(), "Stored secret in OS keyring");
        Ok(())
    }

    fn get_secret(&self, key: SecretKey) -> Result<Option<SecretValue>> {
        let entry = self.entry(key)?;
        match entry.get_password() {
            Ok(password) => {
                if password.trim().is_empty() {
                    Ok(None)
                } else {
                    Ok(Some(SecretValue(password)))
                }
            }
            Err(keyring::Error::NoEntry) => Ok(None),
            Err(err) => Err(PushBotError::SecretStore(err.to_string())),
        }
    }

    fn delete_secret(&self, key: SecretKey) -> Result<()> {
        let entry = self.entry(key)?;
        match entry.delete_credential() {
            Ok(()) | Err(keyring::Error::NoEntry) => {
                debug!(secret = key.as_key_name(), "Removed secret from OS keyring");
                Ok(())
            }
            Err(err) => Err(PushBotError::SecretStore(err.to_string())),
        }
    }
}

/// Thread-safe in-memory secret store for deterministic unit and integration tests.
#[derive(Debug, Default)]
pub struct MemorySecretStore {
    values: RwLock<HashMap<SecretKey, String>>,
}

impl MemorySecretStore {
    /// Creates an empty in-memory secret store.
    pub fn new() -> Self {
        Self::default()
    }
}

impl SecretStore for MemorySecretStore {
    fn set_secret(&self, key: SecretKey, value: &str) -> Result<()> {
        let validated = SecretValue::new(value)?;
        let mut guard = self
            .values
            .write()
            .map_err(|_| PushBotError::SecretStore("secret lock poisoned".to_string()))?;
        guard.insert(key, validated.expose().to_string());
        Ok(())
    }

    fn get_secret(&self, key: SecretKey) -> Result<Option<SecretValue>> {
        let guard = self
            .values
            .read()
            .map_err(|_| PushBotError::SecretStore("secret lock poisoned".to_string()))?;
        Ok(guard.get(&key).cloned().map(SecretValue))
    }

    fn delete_secret(&self, key: SecretKey) -> Result<()> {
        let mut guard = self
            .values
            .write()
            .map_err(|_| PushBotError::SecretStore("secret lock poisoned".to_string()))?;
        guard.remove(&key);
        Ok(())
    }
}

/// Computes the non-sensitive [`SecretsStatus`] summary from any [`SecretStore`].
pub fn secrets_status(store: &dyn SecretStore) -> Result<SecretsStatus> {
    Ok(SecretsStatus {
        has_github_token: store.has_secret(SecretKey::GitHubToken)?,
        has_llm_api_key: store.has_secret(SecretKey::FreeLlmApiKey)?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn memory_secret_store_lifecycle_and_redaction() {
        let store = MemorySecretStore::new();
        assert_eq!(
            secrets_status(&store).expect("status query should succeed"),
            SecretsStatus::default()
        );

        store
            .set_secret(SecretKey::GitHubToken, "ghp_example_secret_123456")
            .expect("set github token");
        store
            .set_secret(SecretKey::FreeLlmApiKey, "sk-example-llm-key-123456")
            .expect("set llm key");

        let status = secrets_status(&store).expect("status query");
        assert!(status.has_github_token);
        assert!(status.has_llm_api_key);

        let token = store
            .get_secret(SecretKey::GitHubToken)
            .expect("get token")
            .expect("token present");
        assert_eq!(token.expose(), "ghp_example_secret_123456");
        assert_eq!(format!("{token:?}"), "SecretValue([REDACTED])");

        store
            .delete_secret(SecretKey::GitHubToken)
            .expect("delete token");
        assert!(!store
            .has_secret(SecretKey::GitHubToken)
            .expect("has_secret after delete"));
        // Deleting again should remain idempotent.
        store
            .delete_secret(SecretKey::GitHubToken)
            .expect("idempotent delete");
    }

    #[test]
    fn rejects_empty_secret_values() {
        let store = MemorySecretStore::new();
        let err = store
            .set_secret(SecretKey::FreeLlmApiKey, "   ")
            .expect_err("empty secret must fail");
        assert!(matches!(err, PushBotError::SecretStore(_)));
    }
}
