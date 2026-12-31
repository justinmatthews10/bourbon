# Development harness and build plan

The harness is the loop Claude (and you) work inside: one command proves the app works, CI repeats it on every push, and every feature from `docs/product/story-map.md` arrives with a test. It gets built **before** any features.

## 1. One command: `bin/check`
Runs everything the Laravel Rust docs list as pre-PR checks, plus our end-to-end tests:
```
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo nextest run          # #[laravel::test] HTTP tests (cargo test also works)
npm run check              # frontend format + lint + types (Vite Plus)
npm run types:check
npx playwright test        # browser end-to-end (not built into Laravel Rust; we add it)
```
- `bin/check --fast` skips Playwright, for the inner loop.
- `bin/check` also runs security scans: `gitleaks`, `cargo audit`, `cargo deny check`, `npm audit --omit=dev --audit-level=high`.
- Exit code ≠ 0 means not done. Claude reports the failing output instead of saying "done."
- **Time budgets** (measured with `hyperfine` in Phase 1 and recorded here): `bin/check --fast` < 90s on your Mac; CI < 15 min. If a budget is blown, fix the loop before adding features.

**Three speeds of checking:**
| When | What runs |
|---|---|
| End of each Claude turn (Stop hook) | `cargo check` + `npm run types:check`, only if files changed |
| Before `git push` (pre-push hook) | `bin/check --fast` |
| CI | everything in `bin/check` but the browser tests |
| Before a merge to `main` or a `v*` tag | full `bin/check` on the Mac, on exactly that version: GitHub doesn't run the browser tests |

## 2. Test layers
| Layer | Tool | What it covers |
|---|---|---|
| HTTP / feature | `#[laravel::test]` + `refresh_database` (each test gets its own Postgres DB) | Every story's acceptance criteria: auth rules, age gate, shelf state changes, 27 CFR validation, admin-only routes, privacy (user A can't see user B's shelf) |
| Fakes | `storage::fake`, `queue::fake` | Uploads without touching R2 |
| Unit | plain `#[test]` | Pure logic: CFR rules, flavor-tag mapping, export JSON shape |
| Browser QA (per story) | `qa-tester` agent: Playwright MCP for exploration, Playwright scripts for the matrix | Each AC run as a user, exploratory charters, boundaries and state changes, Chromium / WebKit at phone and desktop sizes in light and dark mode, keyboard flow, console and network errors. Bugs come with a failing `e2e/qa-probe-*` spec that becomes a regression test |
| End-to-end | Playwright (Chromium, plus mobile viewport) | Golden paths: sign up → add bottle → rate it; open a bottle, finish it and see the entry move to Tasted (then Undo); admin approves a submission; Analytics on the seeded shelf, each chart's "Show as table" (charts checked by `data-testid` and table text, never pixels) |

Rule: **every MVP story gets at least one HTTP test named after it** (e.g. `story_2_7_open_a_sealed_bottle`). A story without a test isn't done.

**Required test patterns:**
- **Ownership:** for every user-owned resource (shelf entry, bottle, tasting, photo, export), user B requesting user A's record gets 404.
- **Security (ASVS L1):** one named test per item in `architecture.md` → Security baseline (e.g. `sec_session_rotates_on_login`, `sec_upload_rejects_non_image_signature`).
- **Data:** `flavor-tags.csv`: ~30 unique tags, each with a family.
- **Bottle status:** a unit test for every allowed and forbidden move in `decisions.md` I, plus the date-order rules.

**Keeping Playwright stable:**
- CI runs against local Postgres (never Neon), with fixed seed IDs and a frozen clock.
- `retries: 1`, and any test that only passes on retry gets reported as flaky.

## 3. Local services: `docker/compose.yml`
- `postgres:18` (matches Neon): the app database plus throwaway test databases (the user needs CREATE DATABASE, which `refresh_database` requires).
- `seaweedfs` (`chrislusf/seaweedfs`, `server -s3`, port 8333): S3-compatible stand-in for R2, so uploads behave the same locally. (MinIO was the original pick, but its images can no longer be pulled. Checked 2026-12-22.) Verify pre-signed PUT with a content-type limit against it in Phase 1, along with the R2 check in `architecture.md` → Known risks.

`cargo run -- migrate:fresh --seed` gives a full demo dataset:
- flavor tags
- ~20 sample bourbons
- a demo shelf with bottles in every status (sealed, open, finished, and one bourbon whose last bottle is finished), with prices, purchase dates and tagged tastings, enough to draw every analytics chart, plus one bottle with no price
- `stats@example.test`, whose shelf fills every analytics chart (`tests/fixtures/analytics_shelf`, with its dates moved to the present)
- a demo user, a second demo user (for ownership checks) and an admin user (test-only credentials, stored in `.env.example`)
- a big-shelf seed (200 bottles across every state and status) for volume testing, run on request

## 4. Claude Code setup
- **`CLAUDE.md` / `AGENTS.md`**: the scaffold creates these (`CLAUDE.md` imports `AGENTS.md`). We add a project section:
  - where the product docs live, and "read the story before building it"
  - the `bin/check` rule
  - never copy label images or marketing text
  - never run plain `cargo clean`
  - pin and upgrade Laravel Rust only on purpose
- **Agent skills**: the scaffold's 8 skills (`.agents/skills/`: models, validation, auth, testing, inertia-frontend, upgrading…). We add one project skill, **`build-story`**: read story → migration → model → handler → React page → HTTP test → Playwright step if user-facing → `bin/check`.
- **Hooks** in `.claude/settings.json`:
  - After editing a `.rs` file: `cargo fmt` on it.
  - After editing a `.ts`/`.tsx` file: `npm run check:fix`.
  - When Claude stops: `cargo check` + `npm run types:check`, skipped if no files changed. On failure it exits with code 2, so the error goes back to Claude to fix. It checks `stop_hook_active` so it can't loop forever.
  - Git pre-push hook: `bin/check --fast`.
- **Pinned framework:** `laravel = "=0.x.y"` with `Cargo.lock` committed. Upgrades go in their own PR via `upgrading-laravel-rust`.
- **Permissions**: allow `cargo`, `npm`, `npx playwright`, `laravel`, `docker compose`, and `bin/check` without prompts. Deploys and anything touching production stay prompt-only.

## 4b. Review graph (how stories get built)
A whole phase runs through the `implement-phase` skill: stories ordered by dependency, each through `implement-story` on a `phase/<n>` branch, then a phase-wide QA regression pass, the exit gate, and a merge into `develop`, which never deploys. `develop` goes to `main` in one PR when the whole app is done. It saves state in `.graph/phase-<n>/` so it can resume in a new session.

Every story runs through the `implement-story` skill (`.claude/skills/implement-story/`):
1. preflight
2. test plan
3. test-first build (`build-story`)
4. `bin/check` gate
5. **independent reviewers in parallel**: `security-reviewer` (only when risky paths change), `bug-reviewer`, `ux-reviewer` (only when the frontend changes), `standards-reviewer`, and **`qa-tester`** (browser QA on its own app instance, whenever anything a user can see or do changed; method in the `qa-test` skill) (all in `.claude/agents/`)
6. `review-gate` merges the JSON findings and decides PASS/FAIL
7. at most 2 fix rounds, then escalate to you
8. your approval before any commit or PR

Priority: security > bugs > UI/UX > standards > ease of development.
- `calibrate-reviewers` plants 10 known defects to prove the reviewers work. Run it after Phase 3 and after any reviewer change. Pass = ≥9/10 caught, both security defects caught, and at least one browser-only defect caught by `qa-tester`.
- Project Clippy lints (add to `Cargo.toml` in Phase 1):
  ```toml
  [lints.clippy]
  unwrap_used = "deny"
  expect_used = "deny"
  panic = "deny"
  dbg_macro = "deny"
  todo = "deny"
  ```
  (Allowed in tests via `#[cfg(test)]` / `clippy.toml` `allow-unwrap-in-tests = true`, `allow-expect-in-tests = true`.)
- `.graph/` (per-story state, findings, screenshots) is git-ignored.
- Extra review tools to install in Phase 0: `semgrep`, `gitleaks`, `cargo-audit`, `cargo-deny`, `cargo-mutants`, `cargo-nextest`, `hyperfine`; npm dev deps `@axe-core/playwright`, `@lhci/cli`.

## 5. CI/CD: GitHub Actions
| Workflow | When | Steps |
|---|---|---|
| `check.yml` | every `phase/`, `story/`, `fix/` push and every PR; also called by `deploy.yml` | With Postgres + SeaweedFS: `bin/check --no-browser`. Browser tests are off here for now; with the GitHub variable `BROWSER_TESTS` set to `on`, four more computers run a quarter each. Upload Playwright traces on failure. |
| `deploy.yml` | push to `main` (or a `staging/<name>` branch, to try something before merging) | `check.yml` first, unless a merged commit with exactly the same files passed it already, then build the image → Artifact Registry → `bin/deploy staging`: migrate Job → new version with no traffic → `bin/smoke` on its `candidate---` address → switch traffic → smoke again. A failure leaves visitors on the old version. On `main`, labels the image `staging-ok-<sha>` (`bin/mark-image`). A re-run keeps the first label |
| `release.yml` | git tag `v*` | takes the image marked `staging-ok-<sha>` (refuses if there is none) → `bin/deploy production`, same steps → labels the image `production-<sha>`, so the clean-up never deletes it. Labels are never moved. Rollback: shift traffic to the previous revision |
| `backup.yml` | from `main` only: by hand, and nightly once the GitHub variable `NIGHTLY_BACKUPS` is `on` | `bin/backup-job`: a Cloud Run job dumps production → R2 `db-backups/backups/`, then downloads the copy, restores it into an empty Postgres and compares every table's row count. Bucket rules lock backups for 30 days and delete them after 31 |

- GitHub signs in to Google Cloud via Workload Identity Federation (no stored service-account keys).
- Branch protection needs GitHub Pro (or a public repo), so on the free plan GitHub won't block a red merge. `deploy.yml` runs every check itself unless the same files passed before, so a red `main` can't reach staging or production.

## 6. Build phases
Each phase ends with `bin/check` green on the Mac and a merge into `develop`. CI and the staging deploy run once, when the whole app is done.

**Phase 0: Accounts and tools (you, ~1 hour, guided)**
- Install: Rust 1.99+ (rustup), Node LTS, Docker Desktop, the Laravel CLI (`curl -fsSL https://laravel.com/install.sh | sh`), GitHub CLI.
- Create: GitHub repo; Google Cloud project with billing plus a **$1 budget alert**; Neon project (+ `staging` branch); Cloudflare R2 buckets (`bourbon-public`, `bourbon-private`) and API token; Google OAuth client; Resend account (free) for password-reset email.
- You enter passwords, card details and keys yourself. I'll walk you through each screen.

**Phase 1: Scaffold and harness (no features)**
- QA setup (prepared before Phase 1, see `docs/tech/phase-0.md` → Pre-Phase-1 prep): `npx playwright install chromium webkit`; `npx @playwright/mcp@0.0.88 install-browser chrome-for-testing` for the QA tool; Playwright projects `chromium-phone`, `chromium-desktop`, `webkit-iphone` (Firefox dropped 2026-12-22: not needed); the Playwright MCP server in `.mcp.json` (pinned `@playwright/mcp@0.0.88`); check the `mcp__playwright__*` tool names with `claude mcp list` and match them in `.claude/agents/qa-tester.md`; confirm two app instances can run side by side (ports 8000 and 8001, separate databases).
- `laravel new bourbon --rust`, pin crate version, add shadcn/ui, compose, `bin/check`, one HTTP test, one Playwright smoke test, Dockerfile, both workflows, Claude hooks, `build-story` skill.
- **First thing: verify the scaffold assumptions** listed in `architecture.md` → Known risks. If there's no database or cookie session driver, stop and decide before going further.
- Staging + production services, `backup.yml`, `bin/restore-drill` run once, uptime check, error alerts, `max-instances=2`.
- Measure time budgets with `hyperfine` and record them here.
- First deploy: the welcome page and `/up` live on staging, then promoted to production by tag.
- **Harness proof:**
  - Push a commit that deliberately breaks a test → CI must fail and block the merge. Revert → green.
  - Roll back a deliberately broken deploy by shifting traffic, in under 5 minutes.

**Phase 2: Accounts**: email/password (ASVS password rules, throttling), Google login + date-of-birth step, age gate, password reset via Resend, profile, delete account, `user:promote-admin` command (stories 0.x, A.0).

**Phase 3: Catalog**: tables, 27 CFR validation, seed import, search and detail pages, generic bottle illustrations, admin approval queue, add-missing-bourbon. **Answers open question #1:** photo upload to R2 via pre-signed URL.

**Phase 4: Shelf, bottles and tastings**: three states, owned details with "How many?", bottle status (sealed / open / finished, dates, undo, last-bottle-finished → Tasted), search/filter, half-star rating, notes, flavor tags, history (stories 1.x–3.x, including 2.7).

**Phase 5: Export and API**: JSON/CSV export, `RequestGuard` bearer-token auth, `/api/me/export`. **Answers open question #2:** phone-app login works with curl. "Recommendations: coming soon" placeholder.

**Parallel data track** (any time after Phase 1): Claude drafts catalog entries into `data/seed/catalog-drafts/` for admin approval.

**Phase 6: Analytics**: the Analytics page, stories 7.1–7.7 (7.2 and 7.5 were removed and 7.8–7.13 added on 2026-12-30). First write `docs/tech/analytics-expected.md` by hand from the fixture shelf `tests/fixtures/analytics_shelf`, then write the tests against it, then the queries. Run the dataviz palette validator on the chart hue, accent and gray in light and dark mode.

**Phase 7: Friends** (stories 8.1–8.6). **Runs before Phase 6** (the user, 2026-12-27), so the phase before it is 5. Groundwork first and alone, then four builders side by side, one shared review. The graph, who owns which file, and the rules settled up front are in `phase-7-plan.md`: P1 starts from that file. **Exit items:** `sec_friends_every_page_keeps_secrets` gets a 200 from every friend page, and the privacy page is changed.

**Phase 8: Backups that run every night** (the user, 2026-12-28). **Runs after Phase 6**, so the order is 7, 6, 8. A checklist like Phase 1, with no stories. Why: GitHub's timer didn't start `backup.yml` on the first night it was due (2026-12-28), although `NIGHTLY_BACKUPS` is `on`, and nothing warns anyone about a missed night. The only backup with live data so far was started by hand on 2026-12-28 (17 tables, 2,119 rows; its own restore test passed), and the bucket deletes it after 31 days.
1. Take a new backup of the live data with `bin/backup-job run`. It can be done earlier if the user asks, as on 2026-12-28.
2. Practice restoring it with `bin/restore-drill`, which prints the rows per table, and compare those with the live site. Write down the steps for putting a backup back into the live site, which don't exist yet.
3. Have Google Cloud Scheduler start the `bourbon-backup` job every night, from an account that can do nothing else. Check the price first. Then turn off GitHub's schedule, so there aren't two.
4. Email the user when a night is missed, not only when a backup fails.

**Exit items:** two nights in a row started by the timer, a restored backup with real rows in it, and a test alert that arrived for a missed night.

**Phase 10: the friends redesign** (stories 8.7–8.13; the user, 2026-12-31). Groundwork alone, then four builders side by side, one shared review. Who owns which file and what was settled first: `phase-10-plan.md`. **Exit items:** `sec_friends_every_page_keeps_secrets` opens every new address, and the numbers of `friend-stats-expected.md` match.

(The map and visits, formerly Phase 5, are parked: `docs/product/optional-features.md` → Parked.)

## 6b. Story → tables → tests → phase
Every MVP story, the tables it touches, its planned test names (HTTP unless marked), and its phase. A story with no test, or a table no story uses, is a gap. Ownership tests apply wherever a user-owned table is listed.

| Story | Tables | Planned tests | Phase |
|---|---|---|---|
| 0.1 Sign up / log in | users, sessions | `story_0_1_*`, `sec_password_*`, `sec_login_*`, `sec_session_*`; e2e sign-up | 2 |
| 0.2 Age gate | users | `story_0_2_under_21_rejected`, `story_0_2_google_asks_dob` | 2 |
| 0.3 Delete account | users + all user-owned, photos (R2) | `story_0_3_deletes_everything_incl_r2`, `story_0_3_keeps_approved_submissions` | 2 |
| 0.4 Reset password | users, cache | `story_0_4_*`, `sec_reset_*`; e2e reset | 2 |
| 0.5 Light or dark | none (a cookie) | `story_0_5_*`; e2e `story-0-5-light-or-dark` | after 10 |
| A.0 Promote admin | users | `story_a_0_command_promotes`, `story_a_0_non_admin_403` (lowercase `a`: Rust warns on capitals), `sec_demoted_admin_loses_access_at_once` | 2 |
| 2.1 Search catalog and add | products, product_aliases, images, shelf_entries, bottles | `story_2_1_add_owned_in_3_taps` (e2e), `story_2_1_results_show_image_proof_age` | 3 (search) / 4 (add to shelf) |
| 2.2 Pick a release | releases, bottles | `story_2_2_page_lists_batches_years_and_picks`, `story_2_2_add_without_release` | 3 (list on the bourbon page) / 4 (pick one while adding a bottle) |
| 2.5 Add a missing bourbon | submissions, products | `story_2_5_pending_404_for_others` | 3 |
| A.1 Approve / merge | submissions, products, shelf_entries, bottles, tastings | `story_A_1_merge_keeps_stronger_state`, `story_A_1_merge_moves_bottles`, `story_A_1_nothing_public_unapproved` | 3 |
| 1.1 Search my shelf | shelf_entries, bottles, tastings | `story_1_1_shows_state_rating_bottle_counts`, `story_1_1_a_big_stash_takes_no_more_queries` | 4 |
| 1.2 Filter my shelf | shelf_entries, bottles, products | `story_1_2_filters_combine`, `story_1_2_killed_matches_finished` | 4 |
| 1.3 Sort my shelf | shelf_entries, bottles, tastings, products, users | `story_1_3_sort_applies_to_grid_and_list`, `story_1_3_unrated_go_last`, `story_1_3_recently_added_goes_by_when_it_was_added`, `story_1_3_moving_to_tasted_is_not_adding`, `story_1_3_choice_remembered`, `story_1_3_search_keeps_relevance_order` | 4 |
| 2.3 Owned details | bottles | `story_2_3_how_many_creates_n_sealed` | 4 |
| 2.4 Move between states | shelf_entries | `story_2_4_keeps_ratings` | 4 |
| 2.6 Personal photo | photos, bottles | `story_2_6_only_owner_sees`, `sec_upload_rejects_non_image_signature`, `story_2_6_exif_stripped` | 4 |
| 2.7 Bottle status | bottles, shelf_entries | unit: every move in `decisions.md` I; `story_2_7_open_a_sealed_bottle`, `story_2_7_finish_rejects_date_before_open`, `story_2_7_last_finished_moves_to_tasted`, `story_2_7_undo`, `story_2_7_other_user_404`; e2e open → finish → Undo | 4 |
| 2.8 Fix a mistake | bottles, shelf_entries | `story_2_8_edit_keeps_date_rules`, `story_2_8_removing_the_last_bottle_restores_the_state`, `story_2_8_other_user_404` | 4 |
| 2.9 Blanton's letters | bottles | `tests/stoppers.rs`: one set for every Blanton's, the forms, refusals, merges, the export, `sec_2_9_friends_see_only_letters_of_bottles_they_see`; e2e `story-2-9-stoppers.spec.ts` | after 7 |
| 2.10 A bottle that looks like the real one | none | e2e `story-2-10-bottle-looks.spec.ts`: a known brand, an unknown one, and every recipe against the catalog's drafts | after 7 |
| 2.11 Sort and filter the catalog | products, shelf_entries | `tests/catalog_browse.rs`: `story_2_11_each_whiskey_is_of_one_kind`, `story_2_11_filters_work_alone_together_and_in_a_search`, `story_2_11_sorts_with_ties_by_name_and_unknowns_last`, `story_2_11_a_search_starts_with_the_best_match`, `story_2_11_a_page_past_the_end_keeps_everything_asked`, `story_2_11_proof_ranges_start_at_their_first_number`, `story_2_11_on_my_shelf_goes_by_my_own_shelf`, `story_2_11_the_page_says_what_was_asked`, unit `story_2_11_every_other_whiskey_is_of_one_kind`, `sec_2_11_no_filter_or_sort_shows_a_hidden_whiskey`; e2e `story-2-11-sort-and-filter-the-catalog.spec.ts` | after 10 |
| 3.1 Rate | tastings, shelf_entries | `story_3_1_rating_adds_tasted` | 4 |
| 3.2 Review | tastings, tasting_flavor_tags, flavor_tags | `story_3_2_stars_only_ok` | 4 |
| 3.3 Multiple tastings | tastings | `story_3_3_latest_on_shelf_average_on_page` | 4 |
| 3.4 Fix a tasting | tastings | `story_3_4_removing_updates_rating_and_average`, `story_3_4_other_user_404` | 4 |
| 6.1 Export | all user-owned | `story_6_1_json_shape` (unit), `story_6_1_includes_bottle_status_dates` | 5 |
| 6.2 Coming-soon placeholder | none | `story_6_2_placeholder_in_nav` (e2e) | 5 |
| 7.1 Summary tiles | bottles | `story_7_1_paid_counts_sealed_and_open_only`, `story_7_1_unpriced_not_counted_as_zero`, `story_7_1_cost_per_pour_uses_size`, `story_7_1_no_market_wording`, `story_7_1_only_my_bottles` | 6 |
| 7.3 Rating vs price | bottles, tastings, products | `story_7_3_matches_fixture`, `story_7_3_best_buy_tie_goes_to_cheaper`, `story_7_3_unpriced_not_plotted` | 6 |
| 7.4 What I love | tastings, tasting_flavor_tags, flavor_tags | `story_7_4_matches_fixture`, `story_7_4_untagged_stay_in_denominator` | 6 |
| 7.6 Proof spread | bottles, releases, products, tastings | `story_7_6_release_proof_overrides`, `story_7_6_best_range_needs_2_tastings` | 6 |
| 7.7 Style mix | bottles, products | `story_7_7_multi_style_counts_once_each` | 6 |
| 7.8 Buy again | tastings, bottles, products | `story_7_8_matches_fixture`, `story_7_8_needs_4_stars_before_rounding`, `story_7_8_last_paid_is_the_newest_purchase_with_a_price`, `sec_7_8_only_my_bottles_and_ratings` | after 6 |
| 7.9 Not tried yet | bottles, tastings, products | `story_7_9_open_ones_first_then_by_name`, `story_7_9_the_first_10_and_how_many_there_are`, `sec_7_9_only_my_bottles_and_ratings` | after 6 |
| 7.10 Top distilleries | bottles, products, tastings | `story_7_10_matches_fixture`, `story_7_10_capitals_do_not_make_it_different`, `story_7_10_the_top_8_then_by_name_with_the_bought_in_ones_apart`, `sec_7_10_only_my_bottles_and_ratings` | after 6 |
| 7.11 Rarity mix | bottles, releases, products | `story_7_11_matches_fixture`, `story_7_11_release_rarity_overrides`, `sec_7_11_only_my_bottles` | after 6 |
| 7.12 Best-rated styles | tastings, products | `story_7_12_matches_fixture`, `story_7_12_each_whiskey_counts_once`, `story_7_12_highest_before_rounding_then_more_whiskeys`, `sec_7_12_only_my_ratings` | after 6 |
| 7.13 At store prices | bottles, products, submissions | `story_7_13_matches_fixture`, `story_7_13_rounds_only_the_sum`, `story_7_13_a_suggestion_gets_no_store_price`, `story_7_13_own_value_stays_when_a_bottle_moves`, `story_7_13_merge_keeps_own_values_and_one_store_price`, `story_7_13_the_list_leaves_an_admins_price_alone`, `sec_7_13_nobody_reads_or_sets_someone_elses_own_value`, `sec_7_13_only_admins_set_or_see_a_store_price`, `sec_friends_every_page_keeps_secrets`; e2e `story-7-13-store-prices.spec.ts` | after 6 |
| 8.x Friends groundwork | friendships, blocks, users | `sec_friends_every_page_keeps_secrets` (strangers get a 404), `sec_8_4_unapproved_whiskeys_leave_no_trace`, `sec_8_6_an_unapproved_whiskey_shows_nobody` | 7 |
| 8.1 Username and what friends see | users | `story_8_1_no_username_means_not_found`, `story_8_1_username_rules`, `story_8_1_capitals_do_not_make_it_different`, `story_8_1_notes_start_hidden`, `story_8_1_saving_goes_back`, `story_8_1_privacy_page_says_what_friends_see` (e2e), `sec_8_1_a_missing_switch_stays_as_it_is` | 7 |
| 8.2 Add a friend | friendships, blocks, users | `story_8_2_search_shows_only_usernames`, `story_8_2_nothing_shared_until_accepted`, `story_8_2_both_asked_makes_friends`, `story_8_2_declined_stays_quiet`, `story_8_2_day_limit`, `story_8_2_day_limit_holds_for_any_24_hours`, `sec_friends_trying_usernames_has_a_limit_per_person`, `sec_friends_only_the_asked_person_accepts`; e2e share link → sign up → username → Add (written after the merges), and two people asking at the same moment | 7 |
| 8.3 See, remove, block | friendships, blocks | `story_8_3_removing_ends_both_sides`, `story_8_3_blocked_cannot_find_or_ask`, `story_8_3_dot_for_a_request`, `story_8_3_deleted_account_leaves_nothing`, `story_8_3_a_block_counts_after_the_other_one_ended_it`, `sec_friends_a_block_needs_someone_who_was_shown`; e2e a former friend's page after Back and in an open tab | 7 |
| 8.4 Friend's profile and stash | users, shelf_entries, bottles, tastings, tasting_flavor_tags, products | `story_8_4_uses_my_sort`, `story_8_4_killed_is_an_ordinary_word`, `story_8_4_finished_shows_as_tasted`, `story_8_10_chips_count_what_they_leave` (replaced "In common"), `story_8_4_switched_off_tabs_are_gone`, `story_8_10_a_big_stash_takes_no_more_queries`; e2e no button changes anything | 7 |
| 8.5 Feed | bottles, tastings, shelf_entries, users | `story_8_5_groups_a_day_of_bottles`, `story_8_5_found_needs_shared_wishlist`, `story_8_5_undo_removes_the_line`, `story_8_5_dot_until_opened`, `story_8_5_many_friends_take_no_more_queries` | 7 |
| 8.6 Friends on a whiskey's page | shelf_entries, bottles, tastings | `story_8_6_only_friends_listed`, `story_8_6_notes_follow_the_switch`, `story_8_6_many_friends_take_no_more_queries` | 7 |
| 8.7 Friends page | friendships, users, shelf_entries, bottles, products | `story_8_7_one_meaning_for_what_we_have_in_common`, `sec_8_7_a_private_stash_has_nothing_to_compare`, `sec_8_7_unapproved_and_finished_never_count_as_owned`, `story_8_7_cards_show_the_4_newest_they_own`, `story_8_7_hint_prefers_what_i_want`, `sec_8_7_cards_follow_the_switches`, `story_8_7_many_friends_take_no_more_queries`; e2e `story-8-7-friends-page.spec.ts`: the first card without scrolling at 390 by 844 | 10 |
| 8.8 Add a friend | friendships, users | `story_8_8_lists_whom_i_asked`, `sec_8_8_declined_looks_like_waiting`, `sec_8_8_a_new_username_stays_unknown_to_whoever_asked`, `sec_8_8_a_block_looks_like_waiting`, `sec_8_8_blocking_again_tells_no_new_name`, `story_8_8_old_requests_are_taken_back_from_search`; e2e `story-8-8-add-a-friend.spec.ts` | 10 |
| 8.9 What friends see | users, blocks | `story_8_9_new_pages_are_there_and_never_kept`, `sec_8_9_the_preview_is_only_ever_about_me`, `sec_8_9_the_preview_shows_what_a_friend_sees`; e2e `story-8-9-sharing.spec.ts`, `story-8-9-preview.spec.ts` | 10 |
| 8.10 A friend's stash | shelf_entries, bottles, tastings, tasting_flavor_tags, products | `story_8_10_chips_count_what_they_leave`, `story_8_10_chips_that_cannot_apply_are_gone`, `sec_8_10_the_top_of_a_friends_page_follows_the_switches`, `sec_8_10_notes_follow_the_switch`, `story_8_10_a_big_stash_takes_no_more_queries`; e2e `story-8-10-friends-stash.spec.ts`: where the first bottle starts, and adding to my wishlist in place | 10 |
| 8.11 You and a friend | shelf_entries, bottles, tastings, products | `story_8_11_four_lists`, `story_8_11_furthest_apart_first`, `story_8_11_only_bottles_i_still_have`, `sec_8_11_lists_follow_the_switches`, `story_8_11_long_lists_say_how_many_more`; e2e `story-8-11-together.spec.ts` | 10 |
| 8.12 A friend's stats | shelf_entries, tastings, tasting_flavor_tags, products | `story_8_12_matches_the_numbers_by_hand`, `sec_8_12_only_the_visible_shelf_counts`, `sec_8_12_a_private_stash_has_no_stats`; e2e `story-8-12-stats.spec.ts` | 10 |
| 8.13 News | bottles, tastings, shelf_entries, users | `story_8_13_a_day_of_adding_is_one_line`, `story_8_13_added_found_and_rated_are_one_line`, `story_8_13_undo_removes_the_part_or_the_line`, `story_8_13_found_needs_shared_wishlist`, `story_8_13_dot_until_opened`, `story_8_13_many_friends_take_no_more_queries`; e2e `story-8-13-news.spec.ts` | 10 |

Tables with no story of their own: `api_tokens` (Phase 5 API, needed by 6.1's `/api/me/export`), `sessions`/cache (infrastructure).

## 7. How we know the harness works
- A fresh clone runs `bin/setup && bin/check` green with no manual steps (the tools it needs are in `README.md`). **Fails if** any step needs undocumented setup.
- A deliberately broken feature makes CI red and blocks merging. **Fails if** CI stays green.
- Every MVP story has a test with its story number. **Fails if** `grep` finds a story with none.
- Production deploys only through `release.yml`, and `/up` returns 200 after each deploy.
- `hyperfine 'bin/check --fast'` stays under 90s; CI under 15 min.
- `bin/restore-drill` restores last night's dump and the smoke tests pass.
- Every ASVS item in `architecture.md` maps to a named test.
