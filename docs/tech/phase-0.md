# Phase 0: Accounts and tools

**Status: COMPLETE (2026-12-22).**

Status as of 2026-12-12. You do every sign-up, password, card and key yourself; Claude only runs CLI steps after you've signed in.

## Tools (done)
| Tool | Version | Notes |
|---|---|---|
| Rust (rustup, stable) + clippy, rustfmt | 1.100.1 | needs 1.99+ ✓ |
| Node / npm | 22.21.0 / 10.9.4 | needs 22.18+ ✓ |
| Docker Desktop | 29.6.2 | running |
| Laravel CLI | 0.5.5 | `~/.laravel/bin` |
| GitHub CLI | 2.96.0 | signed in |
| Google Cloud CLI | 595.0.0 | not signed in yet |
| psql (libpq) | 19.0 | for Neon / restore drills |
| semgrep, gitleaks, hyperfine | 1.189.0, 8.30.1, 2.0.0 | |
| cargo-nextest, cargo-audit, cargo-deny, cargo-mutants | 0.9.152, 0.23.0, 0.22.3, 27.1.0 | |
| npm dev deps (`@axe-core/playwright`, `@lhci/cli`, Playwright) | - | installed in Phase 1, inside the project |

## Accounts (to do, in this order)
Keep every secret out of chat and out of git. Put them in a password manager now; they go into GitHub/Google Secret Manager in Phase 1.

1. **GitHub repo: done 2026-12-22**: https://github.com/justinmatthews10/bourbon (private, empty until Phase 1).
2. **Google Cloud: done 2026-12-13**
   - Signed in with gcloud; project **`bourbon-app-517519`** ("Bourbon App"), billing linked, set as gcloud default.
   - Enabled: Cloud Run, Artifact Registry, Secret Manager, IAM Credentials, Cloud Billing, Billing Budgets.
   - Budget "Bourbon - $1 alert (all projects)": $1 USD on the whole billing account; emails to billing admins at 50%, 90%, 100% of actual spend and 100% of forecast. Budgets alert only; they don't stop spending (`max-instances=2` in Phase 1 caps Cloud Run).
   - Billing turned off on the unused auto-created "My First Project".
3. **Google OAuth client: done 2026-12-13**
   - Google Auth Platform on `bourbon-app-517519`: app "Bourbon", External, status **Testing** (your Gmail is a test user), scopes `openid`, `userinfo.email`, `userinfo.profile` only.
   - Web client **`bourbon-local`**: origin `http://localhost:8000`, redirect `http://localhost:8000/auth/google/callback`. Client ID + secret are in your password manager (never in git or chat).
   - Phase 1: confirm Laravel Rust's dev port and callback path (edit the redirect if different); create `bourbon-staging` and `bourbon-prod` clients. At launch: switch Audience to "In production".
4. **Neon: done 2026-12-13**
   - Project **`bourbon`** (`falling-lab-10490886`), org "Justin", free plan, `aws-us-east-2`, **Postgres 18** (Neon's default; local compose and CI use `postgres:18` to match). History window 6 h.
   - Branches: `main` (`br-withered-cherry-be34qa2c`, production) and `staging` (`br-quiet-pond-bewxemek`, endpoint 0.25 CU, scales to zero). Database `neondb`, role `neondb_owner`.
   - Passwords for `neondb_owner` on `main` and `staging` reset 2026-12-22 (earlier ones were exposed in chat); both pooled connection strings saved in your password manager. To get one again without printing it: `neonctl connection-string <branch> --pooled --project-id falling-lab-10490886 | pbcopy`.
5. **Cloudflare R2: done 2026-12-22**
   - Account `d9e5d044e13f3cdccb3e07015e587356` (jpmatt100's account); `wrangler` signed in.
   - Buckets `bourbon-public` and `bourbon-private`: location ENAM, Standard class, r2.dev public access **off** (turn on for `bourbon-public` in Phase 3, or attach a custom domain).
   - Account API token `bourbon-app`: Object Read & Write, only those two buckets, no expiry, no IP filter. Access Key ID, Secret and S3 endpoint (`https://<account-id>.r2.cloudflarestorage.com`) are in your password manager.
6. **Resend: done 2026-12-22**: API key `bourbon-app` (Sending access) in your password manager. Using the test sender for now; verify a domain before launch.

## Done when
- Each account above exists and its secrets are in your password manager ✓.
- `gcloud auth list` shows your account and `gcloud config get project` shows `bourbon-app-517519` ✓.
- `gh repo view bourbon` works ✓.

## Pre-Phase-1 prep (2026-12-22)
Done before the scaffold, so Phase 1 starts with nothing left to install.

| Item | Result |
|---|---|
| Playwright browsers | Installed with Playwright 1.66.1: Chromium 161 (v1260), WebKit 27.2 (v2413), Firefox 162 (v1589), in `~/Library/Caches/ms-playwright`. Phase 1's `@playwright/test` should be 1.66.x to reuse them; a newer version downloads its own |
| Playwright MCP server | `@playwright/mcp@0.0.88`, pinned in `.mcp.json` (copied to the repo root in Phase 1). Its 25 tools were listed over stdio, and every name in `.claude/agents/qa-tester.md` exists. `browser_run_code_unsafe` is deliberately left out |
| Playwright MCP browser launch | **Works** (2026-12-24): opened the welcome page from a real Claude session. It needs its own Chromium build (1259; the tests use 1260), which is why the first scripted test hung. New machine: `npx @playwright/mcp@0.0.88 install-browser chrome-for-testing` |
| Docker | Running. `postgres:18` pulled (reports 18.7); two databases (`bourbon`, `bourbon_qa`) created side by side in one container |
| R2 stand-in | `minio/minio` and `quay.io/minio/minio` can no longer be pulled. Switched to `chrislusf/seaweedfs` (pulled; bucket create, PUT and GET with a content type all worked). Pre-signed URLs to be checked in Phase 1 |
| Ports | 8000 (app), 8001 (QA app), 5432 (Postgres), 8333 (SeaweedFS S3) are free |
| New skills and agents | `implement-phase`, `qa-test`, `qa-tester` in `.claude/` (copied to the repo in Phase 1) |

## Phase 1: Google Cloud access for GitHub (2026-12-22)
| Piece | Value |
|---|---|
| Region | `us-east5` (Columbus, Ohio): closest Google region to Neon `aws-us-east-2` |
| Workload identity pool / provider | `github` / `bourbon-repo`, issuer `token.actions.githubusercontent.com`, condition: repository id `1507943071` **and** owner id `50888228` (renaming the repo or a look-alike repo can't use it) |
| Deployer | `github-deployer@…`: `roles/run.admin` (project), `roles/artifactregistry.writer` (repo `bourbon` only), act-as `bourbon-run` only. No keys exist |
| Runtime | `bourbon-run@…` (production) and `bourbon-run-staging@…` (staging). Each reads only its own app key and database URL, plus the shared Resend secret. The R2 key is production's only (staging's old access is still to be removed: `before-production.md`). Set up by `bin/setup-secrets core` |
| Images | Artifact Registry `us-east5-docker.pkg.dev/bourbon-app-517519/bourbon`; keeps every image with a label starting with `production` (each release has its own, `production-<sha>`) and the 5 newest, deletes the rest after 7 days |
| GitHub repo variables (not secret) | `GCP_PROJECT_ID`, `GCP_REGION`, `GCP_WIF_PROVIDER`, `GCP_DEPLOY_SA`, `GCP_RUN_SA`, `GCP_IMAGE_REPO` |
| Proof | `gcp-auth-check.yml` (since removed: every deploy proves it) signed in as `github-deployer` with no stored key (run 51230420069) |
