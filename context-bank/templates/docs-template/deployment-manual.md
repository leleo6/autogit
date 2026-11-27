# Deployment & Operations Manual: {{PROJECT_NAME}}

> Target audience: DevOps, SRE, or maintainer responsible for deploying and operating the system.

## 1. Infrastructure & Prerequisites

- **Runtime / Services**: `{{e.g., Node 20, PostgreSQL 16, Redis 7}}`
- **Ports / Networking**: `{{e.g., 3000/tcp HTTP}}`
- **Minimum Resources**: `{{e.g., 1 vCPU, 512 MB RAM}}`

## 2. Environment Variables & Secrets

| Variable | Required | Safe Example | Description |
|----------|----------|--------------|-------------|
| `APP_ENV` | Yes | `production` | Runtime environment |
| `DATABASE_URL` | Yes | `postgresql://user:pass@host:5432/db` | Primary database connection |

- **Secrets storage**: `{{e.g., GitHub Actions Secrets / Doppler / .env on host}}`

## 3. Build & Deployment

```bash
# Build
{{BUILD_CMD}}

# Deploy
{{DEPLOY_CMD}}
```

- **CI/CD triggers**: `{{e.g., push to main runs tests + lint + deploy}}`

## 4. Database & Migrations *(if applicable)*

1. Take backup before migrating.
2. Run migration: `{{MIGRATION_CMD}}`.
3. Deploy application version.
4. Run smoke tests.

## 5. Post-Deployment Verification (Smoke Tests)

- Health endpoint: `GET /health` -> `200 OK`
- Check structured logs for startup errors.

## 6. Rollback, Backups & Monitoring

- **App rollback**: `{{exact command or platform step}}`
- **DB rollback**: `{{restore snapshot / reverse migration strategy}}`
- **Backups & alerts**: `{{schedule and alert destination}}`
