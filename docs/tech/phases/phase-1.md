# Phase 1 report: scaffold and harness

Finished 2026-12-24 on `phase/1`.

## What exists
- The app scaffold, design tokens, local services, and `bin/check` (tests, lint, types, secret and dependency scans, browser tests).
- GitHub runs the same checks, then deploys `main` to staging. Production releases are locked: see `../before-production.md`.
- Backups that restore themselves as a test, and email alerts for server errors and failed jobs.

## Proofs
| Proof | Result |
|---|---|
| A failing test blocks the deploy | Run 51627471325: checks failed, staging job skipped |
| A broken version never reaches visitors | Run 51627491368: smoke test failed before traffic moved; 120 of 120 visits were fine |
| Backup and restore | Run 51626766675, plus a separate drill. Production was empty, so no real rows yet |
| Alert opens on failure | "Bourbon: a job failed" opened after a drill was made to fail |
| `bin/check --fast` time | 2.6 s warm, 14 s on a cold first run (budget 90 s) |
| Full checks on GitHub | About 6 minutes (budget 15) |

## Reviews
| Reviewer | Round 1 | Round 2 |
|---|---|---|
| Security | 5 major, 4 minor | 3 majors fixed, 2 deferred to `before-production.md`; 2 new minors |
| Standards | 2 blockers, 4 major, 7 minor | all fixed; 1 new major (a stale doc line, fixed), 5 minor |

One finding was discarded: that the accessibility scanner doesn't fetch stylesheets. The blocked request only appears once it runs.

## Open
- Everything in `../before-production.md`, including timing a rollback.
- Branch protection needs GitHub Pro or a public repo.
- Base images aren't pinned by digest, and npm has no minimum release age (needs npm 11.10 or newer).
- The demo-seeder guard works, but has no automated test: the framework refuses to run tests in production mode.
