# Laravel Rust: what the scaffold actually gives us

Checked 2026-12-22 against the trial scaffold `laravel new bourbon --rust` (Laravel CLI 0.5.5, crate **`laravel-rust` 0.5.0**) and the docs shipped inside the crate (`~/.cargo/registry/src/*/laravel-rust-0.5.0/docs/`). This answers `architecture.md` → Known risks.

## The six unknowns
| # | Question | Answer | Status | Phase 1 live proof |
|---|---|---|---|---|
| A1 | Database or cookie session driver? | **Yes, both.** Drivers: `database` (the scaffold's `.env.example` default, with a `sessions` migration), `cookie` (encrypted), `redis`, `file`, `memory` (tests). | **Not a blocker** | log in, restart the app, session survives (B12) |
| A2 | Built-in login throttling? | **Yes.** `Auth::attempt(..).throttle(Limit::per_minute(5))`, counted per email and per IPv4 / IPv6 `/64`; fires a `LoginThrottled` event. Separate `rate-limiting` docs for routes. | Use it in Phase 2 | Phase 2 test: 6th bad login → 429 |
| A3 | R2 pre-signed PUT with content-type limit? | **Yes.** `storage::temporary_upload_url_with_type(path, 5.minutes(), "image/jpeg")` returns URL, method and headers. Needs the `s3` Cargo feature, `AWS_ENDPOINT`, and `AWS_USE_PATH_STYLE_ENDPOINT`; the docs name R2 as supported. The docs warn the client can lie about the type, so we still check file signatures (as planned). | Use it in Phase 3 | `curl` PUT to SeaweedFS: right type 200, wrong type 403 (B2) |
| A4 | Which `make:*` generators? | **Only `make:migration`** (plus `make:user` mentioned in docs). No model, handler or test generators: `build-story` writes those by hand, following `.agents/skills/`. | Expected | - |
| A5 | What does `npm run check` run? | `vp check` (Vite Plus: format + lint + types). `npm run check:fix` fixes. `types:check` is `tsc --noEmit`. | As planned | - |
| A6 | Google OAuth shape? | `social::redirect(Provider::GOOGLE)` / `social::user`, routes `/auth/{provider}/redirect` and **`/auth/{provider}/callback`**, env `GOOGLE_CLIENT_ID`, `GOOGLE_CLIENT_SECRET`, optional `GOOGLE_REDIRECT_URI`. OAuth state is kept in the session. | **Matches** the `bourbon-local` client (`http://localhost:8000/auth/google/callback`) | Phase 2 |

## Other differences from our plan
- **Crate name** is `laravel-rust` (imported as `laravel`), declared as `"0.5"`. Pin it to `"=0.5.0"`.
- **Dev server** is `npm run dev` (server + queue worker + Vite, via `concurrently` and `nodemon`), and `cargo run -- serve` for the server alone. The docs said `laravel dev`; update the skills to `npm run dev`.
- **Console commands** run as `cargo run -- <command>` (`migrate`, `migrate:fresh`, `db:seed`, `route:list`, `key:generate`, `queue:work`, `schedule:*`, `workflow:*`).
- **The scaffold ships** `.github/workflows/ci.yml` (fmt, clippy, `cargo test`, `npm run types:check`, `npm run check`, `npm run build`), `.github/dependabot.yml`, `CLAUDE.md`, `AGENTS.md` and 9 skills in `.agents/skills/`. We extend `ci.yml` into `check.yml` and exclude `laravel-rust` from dependabot.
- **Default Cargo features** include `redis` and `sqs`, which we don't use. Drop them and add `s3`.
- **The scaffold writes a `.env`** with a generated `APP_KEY`. It's git-ignored; never commit or print it.
