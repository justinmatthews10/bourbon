---
name: implement-story
description: Implement one story from docs/product/story-map.md through the review graph - test plan, test-first build, bin/check gate, independent parallel reviewers (security, bugs, UI/UX, standards) plus browser QA, merged gate, at most 2 fix rounds, then the user's approval. Use whenever asked to implement, build or code a story (e.g. "implement story 2.1") or a phase's stories. Run it from the main session, since it spawns the reviewer subagents.
---

# Implement a story through the review graph

```
N0 Preflight ─► N1 Test plan ─► N2 Build ─► N3 Gate ─► N4 Route + review (parallel) ─► N5 Merge (review-gate)
                                              ▲                                              │
                                              │                 PASS ───────────────────────►├─► N7 Approval
                                              └──── N6 Fix (round ≤ 2) ◄── FAIL ─────────────┤
                                                                         FAIL after round 2 ─┴─► Escalate to user
```

Priority when concerns conflict: **security > bugs > UI/UX > coding standards > ease of development.**
Inside a phase, independent stories are built side by side and reviewed together (`implement-phase` → Working in parallel). Never merge to `main` yourself.

## State
Keep `.graph/<story-id>/state.json` (`.graph/` is git-ignored):
```json
{ "story": "2.1", "branch": "story/2.1-add-from-catalog", "base": "main", "node": "N4", "round": 1,
  "reviewers": ["bug", "standards", "ux", "security"], "status": "in_progress" }
```
Update it as you enter each node. If a session restarts, resume from `node`.

## N0 Preflight
1. Working tree is clean. Create the branch `story/<id>-<slug>` from an up-to-date **base**: `develop` when run on its own, or `phase/<n>` when run by the `implement-phase` skill. Record it as `base` in the state file.
2. Read the story and its acceptance criteria (AC) in `docs/product/story-map.md`, the rules at its top, the relevant parts of `docs/product/decisions.md`, `docs/product/entities.md`, `docs/tech/architecture.md`, and for any story with a screen, `docs/product/design.md` (its principles, the theme level for that screen in section 2, and the word list in section 6).
3. **Stop and ask the user** if the story depends on an open decision, contradicts a decision, or needs a story that isn't built yet. Don't guess.

## N1 Test plan (before any code)
Write `.graph/<id>/plan.md`:
- One test per AC, named `story_<id with underscores>_<slug>` (e.g. `story_2_1_add_owned_in_three_taps`).
- An **ownership test** if the story touches user-owned data (another user gets 404).
- `sec_*` tests for each ASVS item in `architecture.md` → Security baseline that the story touches (auth, sessions, uploads, tokens).
- A Playwright step (with `data-testid`s) if the story is user-facing, plus the pages the UX reviewer must screenshot.
- For user-facing stories, the top 3 risks QA should aim at (one line each). Not instructions, just pointers.
- Files you expect to touch (by architecture area).
Proceed without asking unless an AC is ambiguous.

## N2 Build
Follow the `build-story` skill: failing tests first, then code until they pass.

## N3 Gate
Run `bin/check --fast`. If the story changed anything in `resources/js/` or `e2e/`, run the full `bin/check` (includes Playwright).
- Up to 3 attempts to fix your own failures. After that, stop and show the user the failing output.
- Never weaken, skip or delete a test to get green. Never add `#[ignore]`, `test.skip`, `@ts-ignore` or `#[allow(clippy::…)]` to pass.

## N4 Route and review (parallel, fresh context)
1. Save the diff: `git diff <base>...HEAD > .graph/<id>/round-<n>/diff.patch` and `git diff --name-only <base>...HEAD > .graph/<id>/round-<n>/files.txt`.
2. Choose reviewers:
   | Reviewer | Runs when |
   |---|---|
   | `bug-reviewer` | always |
   | `standards-reviewer` | always |
   | `ux-reviewer` | anything under `resources/js/`, `resources/views/`, `e2e/` changed |
   | `qa-tester` | anything a user can see or do changed: `resources/js/`, `resources/views/`, `src/routes/`, `src/http/`, or a migration a page reads. Skip for console commands, docs and CI only |
   | `security-reviewer` | anything under `src/routes/`, `src/http/`, `src/models/`, `src/config/`, `database/migrations/` changed, **or** the diff mentions `auth`, `session`, `password`, `token`, `upload`, `storage`, `policy`, `query!`, `cookie`, `redirect`, `admin` |
3. For the UX reviewer, make sure the app is running with seeded data (`cargo run -- migrate:fresh --seed`, then `npm run dev` in the background) and pass its URL. The QA tester starts **its own** instance (database `bourbon_qa`, port 8001), so its test data never disturbs the UX screenshots.
4. **Spawn all chosen reviewers in one message** (Agent tool, `subagent_type` = the reviewer name) so they run in parallel. Give each one only:
   - story id, base ref, round number, path to `plan.md`, path to `diff.patch` (**QA gets `files.txt` instead of the diff**: it tests behavior, not code);
   - output path `.graph/<id>/round-<n>/<area>.json`;
   - in round 2: the path to the previous gate report, so it re-checks those findings.
   
   **Do not pass your own summary or reasoning.** Reviewers judge the code, not your description of it.
5. **Model per reviewer.** Each agent file sets a default `model`/`effort` (security `opus`/high, bug `sonnet`/high, ux `sonnet`/medium, standards `haiku`/medium, qa `sonnet`/high). Override on the Agent call only per `.claude/model-routing.md` (read by the `model-router` skill): bug and qa → `opus` when the story touches money, age, merges, deletes or concurrency; any reviewer goes up one tier in round 2 if its round-1 report was mostly invalid or missed something the gate later found. Record each override in `.graph/<id>/state.json` under `models` and in `docs/tech/model-routing-log.md`.

## N5 Merge
Follow the `review-gate` skill. It writes `.graph/<id>/round-<n>/gate.json` and `gate.md` with PASS or FAIL.

## N6 Fix (FAIL)
1. Fix every **blocker** and **major**, in priority order.
2. A confirmed bug's probe test (`tests/review_probe_*` / `e2e/review-probe-*` / `e2e/qa-probe-*`) becomes a permanent regression test: rename it to `story_<id>_regression_<slug>` (`e2e/story-<id>-regression-<slug>.spec.ts` for browser ones) and keep it.
3. Re-run N3.
4. Increase `round`. Re-run N4 with only the reviewers that had blockers or majors, **plus** `security-reviewer` if the fix touched a security path.
5. **Round cap:** if round 2 still FAILs, stop. Write `.graph/<id>/escalation.md` (open findings, what you tried, options) and ask the user how to proceed.

## N7 Approval (PASS)
Report to the user:
- ACs → test names (all passing).
- Findings fixed per reviewer, plus the minors left open (each with file:line). Offer to log them in `docs/tech/followups.md`.
- Screenshot paths from the UX reviewer.
- The QA report (`.graph/<id>/round-<n>/qa/report.md`): AC results, browser/device coverage, and its **Not tested** list and questions, quoted as written.
- `bin/check` result and duration.

Then ask for approval. **On its own:** commit and merge into `develop` with `--no-ff`. **Inside `implement-phase`:** commit and merge the story branch into `phase/<n>` with `--no-ff` (no push or PR; the phase PR comes later). Delete any leftover `review_probe` / `review-probe` / `qa-probe` files first.
