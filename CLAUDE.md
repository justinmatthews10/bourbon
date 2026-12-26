@AGENTS.md

# Bourbon project
- Plans: `docs/product/` (what and why: vision, story-map, decisions, design) and `docs/tech/` (architecture, harness, laravel-rust-notes).
- Build work goes through the skills: `implement-phase` (a whole phase) → `implement-story` (one story, review graph). Phase progress lives in `.graph/` (git-ignored).
- Done means `bin/check` exits 0 (`bin/check --fast` for the inner loop). Report failing output; never say "done" on red.
- Local services: `docker compose up -d` (Postgres 18 on 5432, SeaweedFS S3 on 8333). Dev server: `npm run dev` (port 8000). Console: `cargo run -- <command>`.
- Ports: 8000 dev, 8001 QA tester, 8010 Playwright. Databases: `bourbon`, `bourbon_qa`, `bourbon_e2e`, `bourbon_test` (+ numbered copies).
- `laravel-rust` is pinned `=0.5.0`; upgrade only in its own PR with the `upgrading-laravel-rust` skill.
- Secrets never go in chat, docs or git. The user enters them; commands that output them run in the user's Terminal tab.
- No deploys until the whole app is done: finished phases merge into `develop` (never deploys), and all testing is local. Anything merged to `main` deploys to staging, Dependabot PRs included.
- Never commit, push, merge to `main` or deploy without the user's go-ahead.
