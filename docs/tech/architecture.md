# Architecture

Stack: Laravel Rust (0.x beta) + Inertia + React + TypeScript + Tailwind + shadcn/ui, on Google Cloud Run, Neon Postgres, Cloudflare R2. Facts about Laravel Rust come from its docs at laravel.com/rust/docs (0.x), read 2026-12-12.

## Big picture

```
 Browser (React pages via Inertia)          Phone app (later, Expo)
        │  HTTPS                                   │  Bearer token
        ▼                                          ▼
 ┌──────────────── Google Cloud Run (one container, scales to zero) ───────────────┐
 │  bourbon binary  (Laravel Rust: web routes + /api routes + /up health check)    │
 │  + public/build (Vite output), resources/, bootstrap/ssr/ beside the binary     │
 └───────────┬──────────────────────────────┬───────────────────────────────────────┘
             │ DATABASE_URL (TLS, pooled)    │ S3 API (AWS_ENDPOINT = R2)
             ▼                               ▼
      Neon Postgres (free)          Cloudflare R2 (free)
      all app data                  bourbon-public: stock images
                                    photos-staging, photos-production: bottle photos; db-backups

 Cloud Run Job (same image): `bourbon migrate --force`, run on each deploy before traffic switches
```

## Why it's shaped this way
- **One binary, one container.** Laravel Rust compiles the server, commands and migrations into one program. Cloud Run runs it only when requests arrive, which costs $0 at hobby traffic.
- **Nothing is stored on the container's disk.** Cloud Run containers are wiped whenever they stop. So:
  - Uploads use the `s3` disk pointed at R2 (Cargo feature `s3`, plus `AWS_ENDPOINT`). The docs name R2 as supported.
  - Sessions, cache and queue use the database, not files.
- **No background workers in the MVP.** With scale-to-zero, a queue worker or scheduler wouldn't stay running. `QUEUE_CONNECTION=sync` for now.
- **Migrations run as a Cloud Run Job.** The docs say to run `migrate --force` from one place before the new version serves traffic. A Job using the same image does exactly that.

## Code layout (scaffold, plus our additions)
Scaffolded by `laravel new bourbon --rust`:
```
src/
  app.rs                 config, health route (/up)
  routes/web.rs          Inertia pages (session auth, CSRF)
  routes/api.rs          stateless JSON (phone app, export)
  http/handlers/         one module per area (below)
  http/middleware/       admin-only, age-verified
  models/                #[model] structs
  actions/               changes across several tables (accounts.rs: delete an account)
  rules/                 our own validation rules (age 21+, breached passwords)
  catalog/               bourbon label rules (27 CFR Part 5), the draft file format, search text cleanup, what the catalog page lists (`browse.rs`), adding a suggestion, reviewing and merging entries, following merges
  export/                everything someone keeps in the app, as JSON or CSV
  api_tokens.rs          logins of a phone app
  stash/                 people's shelves: adding bottles, opening and finishing them, the state that follows, and what a merge does to them
  friends/               who may see what of whom (access.rs), what two people have in common (compare.rs), requests and blocks, the feed, and one file per page of friends (cards, stash, together, stats)
  analytics/             the numbers on the stats page, one file per part, always about the logged-in person
  config/                database.rs, services.rs (Google OAuth), filesystems.rs (R2)
  console/               our commands: catalog:import, catalog:approve, catalog:prices, user:promote-admin
database/migrations/     forward-only Rust migrations
database/seeders/        catalog sample, demo users, a demo shelf (the flavor tags are in a migration, so production gets them)
resources/js/pages/      React pages (Shelf, Bourbon, Analytics, Admin…)
tests/                   #[laravel::test] HTTP tests
```
Our additions: `e2e/` (Playwright), `docker/` (Dockerfile, compose), `bin/check`, `data/seed/`, `docs/`, `.github/workflows/`.

## Areas (each = handlers + models + pages + tests)
| Area | Pages | Stories |
|---|---|---|
| Auth & account | register (with date of birth), login, Google, profile, delete | 0.x |
| Catalog | search, filters and order, bourbon detail, add-missing form | 2.1, 2.2, 2.5, 2.11 |
| Shelf | My Shelf (tabs Owned/Tasted/Wishlist, search, filters), owned details, bottle status | 1.x, 2.3, 2.4, 2.6, 2.7 |
| Tastings | rate/review on bourbon page, history | 3.x |
| Friends | cards and requests, search, what friends see and its preview, news; a friend's stash, stats, and what you both have; friends on the bourbon page | 8.x |
| Analytics | one page: summary tiles, 2 lists of whiskeys and 7 charts, each chart with a table view; aggregates computed in SQL, scoped to the current user | 7.x |
| Export | download JSON/CSV; `/api/me/export` | 6.1 |
| Admin | catalog approval queue, merge | A.x |

## Data (Postgres tables)
`users` (role, date_of_birth, google_id, shelf_sort), `products` (incl. `distillery_name` text), `product_aliases`, `releases`, `images` (source_url, license, credit, kind), `shelf_entries` (unique user+product, state, state_before_bottles: where the entry was before its first bottle, for when that bottle is removed), `bottles` (one row per physical bottle: status `sealed`/`open`/`finished`, `opened_on`, `finished_on`, price, store, purchase_date, size_ml default 750; no quantity), `tastings`, `flavor_tags`, `tasting_flavor_tags`, `photos` (owner, bottle, random file name, how long its upload address works; both owner and bottle empty means its files are to be deleted), `submissions`, `api_tokens` (sha256 hash), plus sessions/cache tables.
Bottle status rules (allowed moves, date order, last-bottle-finished moves the shelf entry to Tasted) live in one Rust module (`src/stash/`), run in the same database transaction as the status change, with unit tests for every move in `decisions.md` I.
Validation from 27 CFR Part 5 (BiB = 100 proof and 4+ years, etc.) lives in one Rust module (`src/catalog/label_rules.rs`) used by the importer, both forms and the admin approval screen.
Every change to a shelf locks the person's row, then the bourbon's, before it reads anything (`src/stash/lock.rs`), so two taps take turns and nothing lands on a bourbon that's being merged.
A bottle's or tasting's release must belong to its bourbon: the foreign key covers both columns. A release that moves in a merge takes its bottles and tastings along.
A submission's review status is its product's `status`, not a second column, so the two can't disagree. Catalog search compares `search_key(...)`, a database function that ignores case and punctuation.
A product's `updated_at` is its version in the review queue: anything that changes a product, its aliases or its releases must set it, so a form left open in an old tab is refused (`src/catalog/review.rs`).

## Auth
- **Web:** built-in session auth. Google login through the built-in OAuth support. Registration requires a date of birth showing age 21+.
- **Admin:** `role = admin` checked by a `#[policy]` and an admin middleware.
- **Phone app / API:** `src/api_tokens.rs`, routes in `routes/api.rs`. `POST /api/login` takes the same email and password as the login page, through the same check and the same limits (`session::prove`), and gives a random token. `api_tokens` keeps its SHA-256 and a mark of the password it was made with, so a changed or removed password ends every token without anyone having to remember to. They also end after 90 days, on `DELETE /api/login`, with `Log out all phones` on the profile, and with the account. `/api` ignores cookies. No website may use it (`no_websites`, CORS), and backups leave the tokens out.
- **Export:** `src/export/` gathers one person's data. The files on the profile page and `GET /api/me/export` use the same function. Shape: `docs/product/export-format.md`.

## Photos
- **Sending:** the page draws the photo again as an upright JPEG of at most 1600 pixels a side (`lib/prepare-photo.ts`), which
  leaves its hidden data behind. It asks the server for an address (`POST /bottles/{id}/photo/uploads`) that takes one JPEG of
  that exact size for 5 minutes, and sends the file straight to storage. We sign that address with the AWS library ourselves,
  because the framework's own can't fix the size.
- **Checking** (`src/photos/`): `PUT /bottles/{id}/photo` reads the file (at most 2 MB), allows only the parts of a JPEG that draw
  the picture, and decodes it. It then saves a copy of exactly what it checked. The upload address can't touch that copy.
- **Showing:** links work for 15 minutes and are made for each page view, on the owner's pages only.
- **Deleting:** a `photos` row outlives its bottle and its person, and goes only after its files are gone. `photos::clean_up` runs
  after every change, when the server starts and every hour, so it catches up after storage was down.
- **Without storage settings** (`AWS_BUCKET` and both keys) there are no photo controls and everything else works.
- Stock images come from the public bucket with credits on the page.

## Configuration
Env vars (from the docs): `APP_ENV=production`, `APP_DEBUG=false`, `APP_KEY`, `APP_URL`, `DATABASE_URL`, `DB_MAX_CONNECTIONS=5`, `FILESYSTEM_DISK=s3`, `AWS_ACCESS_KEY_ID`, `AWS_SECRET_ACCESS_KEY`, `AWS_DEFAULT_REGION=auto`, `AWS_BUCKET`, `AWS_ENDPOINT`, `SESSION_*`, `CACHE_STORE=database`, `QUEUE_CONNECTION=sync`, `SERVER_HOST=0.0.0.0`, `SERVER_PORT=8080` (Cloud Run's port), plus Google OAuth client id/secret.
Secrets live in Google Secret Manager and are mounted into Cloud Run as env vars.

## Environments
| | Database | Storage | Run by |
|---|---|---|---|
| Local | Postgres in Docker Compose | SeaweedFS in Compose (`chrislusf/seaweedfs`, S3-compatible, stands in for R2; MinIO stopped publishing free Docker images) | `npm run dev` |
| CI | Postgres service container | SeaweedFS from `compose.yaml` | GitHub Actions |
| Production | Neon (pooled URL, TLS) | R2 | Cloud Run |

## Staging, releases and rollback
- Two Cloud Run services from the same image: `bourbon-staging` (Neon `staging` branch, its own R2 prefix) and `bourbon` (production). Both free tier.
- Merge to `main` → deploy to staging. Push a git tag `v*` → promote **the same image** to production.
- **Rollback:** shift traffic to the previous Cloud Run revision (`gcloud run services update-traffic`), well under 5 minutes. Every release's image is kept (label `production-<sha>`), so older ones can also be deployed again.
- **Expand/contract migrations** (migrations are forward-only): every migration must keep working with the previous app version. Add new columns or tables first, switch code over, and remove old columns only in a later release.

## Backups
- Neon Free keeps only 6 hours of history and 1 manual snapshot, so we keep our own backups.
- `backup.yml` (nightly once the GitHub variable `NIGHTLY_BACKUPS` is `on`) starts a Cloud Run job (`docker/backup`): `pg_dump` → `db-backups/backups/` in R2 → restore that copy into an empty Postgres and compare row counts. Sessions and cache are left out. The bucket locks backups for 30 days and deletes them after 31.
- Don't count on the nightly start yet: GitHub's timer missed its first night. Phase 8 (`harness.md`) replaces it.
- `bin/restore-drill` restores the newest backup into a throwaway Postgres inside the job. Run it in Phase 1, then monthly.
- `bin/setup-monitoring` creates the email alerts (server errors, failed jobs) and, once production is live, its uptime check. Run it again after the first release.

## Observability
- Structured JSON logs → Cloud Logging. Cloud Error Reporting emails on new errors. Cloud Monitoring uptime check on `/up`. All free tier.
- OpenTelemetry tracing (built in) stays off until needed.

## Security baseline (OWASP ASVS Level 1)
Each item has a named test (see `harness.md`):
- Passwords: ≥12 characters, breached-password check (HIBP k-anonymity range API), no composition rules.
- Login: generic errors, rate limited per account and IP.
- Sessions: `Secure`/`HttpOnly`/`SameSite=Lax` cookies, new session ID on login, logout invalidates. **Sessions must use the database or cookie driver, never files** (Cloud Run restarts).
- Two cookies aren't encrypted, because the browser sets them. `time_zone`: the browser sets it (`lib/time-zone.ts`), so friends' news goes by the person's own days. Anything unknown in it counts as UTC (`src/http/time_zone.rs`). `theme`: light or dark, if chosen (`lib/theme.ts`). The server puts it on the page as a class and keeps it for 400 days; anything unknown means the device decides (`src/http/middleware/theme.rs`).
- CSRF on web routes (built in). Security headers middleware: CSP, `X-Content-Type-Options: nosniff`, `Referrer-Policy`.
- Password reset: single-use, ≤1 hour, same response for unknown emails. The framework keeps a hash of each link in the cache table, so clearing the cache cancels open links. Mail via Resend.
- Every user-owned record is looked up **scoped to the current user** (another user's ID → 404). Admin routes return 403 for non-admins.
- Uploads:
  - The pre-signed URL is limited to image content types.
  - After upload, the server checks the file's size, signature and contents, and keeps its own copy.
  - The client strips EXIF/GPS and resizes first.
  - Random object keys; private bucket with short-lived signed URLs.
- API tokens: SHA-256 hashed, shown once, end with the password, after 90 days, or when the person ends them. At most 20 each.

## Cost caps
Cloud Run `max-instances=2` per service; per-user upload rate limit; $1 Google Cloud budget alert.

## Known risks
- **Beta churn:** pin the exact `laravel` crate version (`=0.x.y`) and commit `Cargo.lock`. Upgrade only in its own PR using the scaffold's `upgrading-laravel-rust` skill, with `bin/check` green before and after. Exclude the crate from automated dependency bots.
- **Unverified in the docs (check first in Phase 1):**
  - a database or cookie session driver (**blocks deploy if missing**);
  - built-in login throttling;
  - R2-compatible pre-signed PUT uploads with content-type limits;
  - which `make:*` generators exist (only `make:migration` is documented);
  - what `npm run check` runs;
  - the Google OAuth config shape.
- **No official Dockerfile:** we write one (multi-stage: Rust 1.99 + Node build, then slim runtime with binary + `public/`, `resources/`, `bootstrap/ssr/`).
- **Cold starts:** Cloud Run wakes in about 1s, and Neon's free tier also sleeps, so the first request after idle is slower. That's acceptable for a hobby app.
- **Shared Cargo build cache:** the scaffold sets a shared build-dir. Never run plain `cargo clean`.
