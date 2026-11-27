# Common Commands

Quick reference of frequent commands across ecosystems.

## Node.js / TypeScript (pnpm)

```bash
# Install deps
pnpm install

# Dev
pnpm dev                    # Dev server (Next.js, Vite, etc.)
pnpm build                  # Production build
pnpm start                  # Production server

# Testing
pnpm test                   # Unit tests (watch)
pnpm test:ci                # CI mode (coverage)
pnpm test:e2e               # E2E tests (Playwright/Cypress)

# Lint/Format
pnpm lint                   # ESLint
pnpm lint:fix               # Auto-fix
pnpm format                 # Prettier
pnpm typecheck              # tsc --noEmit

# DB (Prisma)
pnpm db:generate            # prisma generate
pnpm db:push                # prisma db push (dev)
pnpm db:migrate             # prisma migrate dev
pnpm db:studio              # prisma studio
pnpm db:seed                # prisma db seed

# Git hooks
pnpm prepare                # husky install
```

## Python (uv / poetry)

```bash
# uv (recommended, fast)
uv sync                     # Install deps
uv run pytest               # Tests
uv run ruff check .         # Lint
uv run ruff check . --fix   # Auto-fix
uv run mypy .               # Type check
uv run python -m src        # Run module

# Poetry
poetry install
poetry run pytest
poetry run ruff check .
```

## Go

```bash
go mod tidy                 # Clean up deps
go build ./...              # Build all
go test ./...               # Tests
go test -race ./...         # Race detector
go vet ./...                # Static analysis
golangci-lint run           # Linter (separate install)
gofmt -w .                  # Format
```

## Docker

```bash
# Build
docker build -t myapp:latest .
docker build --target dev -t myapp:dev .

# Run
docker run -p 3000:3000 myapp:latest
docker compose up -d        # With compose
docker compose logs -f      # Logs

# Utils
docker system prune -f      # Clean up
docker image prune -a       # Unused images
```

## Kubernetes (kubectl)

```bash
# Context
kubectl config get-contexts
kubectl config use-context <name>

# Resources
kubectl get pods -n <ns>
kubectl get svc,ingress -n <ns>
kubectl logs -f deployment/<name> -n <ns>
kubectl exec -it <pod> -n <ns> -- sh

# Deploy
kubectl apply -f k8s/
kubectl rollout restart deployment/<name> -n <ns>
kubectl rollout status deployment/<name> -n <ns>

# Debug
kubectl describe pod <pod> -n <ns>
kubectl top pods -n <ns>
```

## Git

```bash
# Feature workflow
git switch -c feat/new-feature
git add -p                  # Interactive stage
git commit -m "feat(scope): description"
git push -u origin HEAD

# Sync
git fetch --all --prune
git rebase origin/main      # Clean rebase

# Utilities
git log --oneline -20       # Short history
git status -sb              # Compact status
git diff HEAD~3..HEAD       # Diff last 3 commits
git stash push -m "wip"     # Named stash
git stash pop

# Fixups
git commit --fixup <hash>
git rebase -i --autosquash origin/main
```

## Database (PostgreSQL)

```bash
# Connect
psql "postgresql://user:pass@host:5432/db"

# Backup/Restore
pg_dump -h host -U user db > backup.sql
psql -h host -U user db < backup.sql

# Manual migrations
psql -h host -U user db -f migration.sql
```

## Linux / Shell

```bash
# Search
rg "pattern"                # ripgrep (fast)
fd "filename"               # modern find
grep -r "pattern" .         # classic

# Processes
htop                        # monitor
kill -9 <pid>
lsof -i :3000               # Port in use

# Files
tar -czf backup.tar.gz dir/
tar -xzf backup.tar.gz
rsync -avz src/ dest/       # Efficient sync

# Permissions
chmod +x script.sh
chown -R user:group dir/
```

## Cloud CLIs

```bash
# AWS
aws s3 sync ./dist s3://bucket --delete
aws lambda update-function-code --function-name fn --zip-file fileb://dist.zip

# GCP
gcloud builds submit --tag gcr.io/project/image
gcloud run deploy service --image gcr.io/project/image --region us-central1

# Vercel
vercel --prod
vercel env pull .env.local
```
