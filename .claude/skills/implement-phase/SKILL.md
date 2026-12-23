---
name: implement-phase
description: Run one build phase of the bourbon app end to end - list its stories from the traceability table, order them by dependency, run each through the implement-story graph on a phase branch, then a phase-wide QA regression, the exit gate and one PR to main for the user to merge. Resumable from disk. Use when asked to "start phase N", "run phase N", "continue the phase" or "implement phase N". Phase 1 (scaffold) runs as a checklist instead of stories. Run it from the main session.
---

# Implement a phase

```
P0 Load ─► P1 Plan + order (user confirms) ─► P2 Story loop ─► P3 Phase QA ─► P4 Exit gate ─► P5 PR to main (user merges) ─► P6 Report
                                               │  implement-story per story, on phase/<n>
                                               └─ escalation or user stop ─► pause (state saved)
```

Rules that never bend:
- You never merge to `main`. Each story is approved by the user at its N7. The phase reaches `main` only through one PR that the user merges.
- Deploys stay prompt-only. Merging to `main` deploys to staging (`deploy.yml`). Production needs the user's `v*` tag.
- One story at a time. Each story's reviewers are subagents, and subagents can't start subagents, so stories can't run in parallel inside a phase.

## State
`.graph/phase-<n>/state.json` (git-ignored), updated at every step:
```json
{ "phase": 4, "branch": "phase/4", "node": "P2",
  "order": ["2.1", "2.3", "2.4", "2.7", "2.6", "1.1", "1.2", "1.3", "3.1", "3.2", "3.3"],
  "stories": { "2.1": "approved", "2.3": "in_progress", "2.4": "pending" },
  "current": "2.3", "notes": [] }
```
Story statuses: pending, in_progress, approved, escalated, skipped (only if the user says so).

**Resuming:** when asked to "continue the phase" (in this session or a new one), read the state and the current story's `.graph/<id>/state.json`, then pick up exactly there. Start a fresh session between stories if the conversation is getting long. Everything needed is on disk.

## P0 Load
1. Read the phase's paragraph in `docs/tech/harness.md` (section 6), the traceability table (section 6b, every row whose Phase column includes `<n>`), and the stories in `docs/product/story-map.md`.
2. Check the previous phase is done: its PR is merged into `main`, and `main` is green in CI. If not, **stop and tell the user**.
3. Create `phase/<n>` from an up-to-date `main`, or check it out if it exists.

## P1 Plan and order → `.graph/phase-<n>/plan.md`
1. **List the stories.** For a story split across phases (e.g. 2.1 "3 (search) / 4 (add to shelf)"), write down which part belongs to this phase.
2. **Find dependencies:**
   - a story that **reads** a table another story **creates or writes** depends on it (use the Tables column);
   - a story whose AC mentions another story's feature depends on it (e.g. 1.1 shows bottle counts, so it needs 2.3);
   - foundation first: migrations and models before pages.
3. **Order** topologically; break ties by lowest story number. A dependency cycle means a story is too big: stop and propose a split.
4. **Phase-specific steps** written in the phase paragraph go in at the right place (e.g. Phase 6 writes `docs/tech/analytics-expected.md` by hand before 7.1; Phase 3 runs `calibrate-reviewers` once real catalog code exists).
5. Show the user the ordered list with a one-line reason per dependency, and wait for "go". They may reorder or drop stories.

## P2 Story loop
For each story in order:
1. Set `current` and mark it in_progress.
2. Run the **`implement-story`** skill with **base = `phase/<n>`** (not `main`). The story branch is `story/<id>-<slug>`, cut from `phase/<n>`.
3. At the story's N7, the user approves. Then, as N7 says: commit, and merge `story/<id>-<slug>` into `phase/<n>` with `--no-ff`. Delete the story branch. No PR per story: the phase PR is the review record, and each story's gate report stays under `.graph/<id>/`.
4. Mark it approved. Briefly tell the user what's next ("2.3 approved. Next: 2.4, which needs 2.3's bottles table.").
5. **Escalation** (a story fails round 2) or a user "stop": mark it escalated or paused, save the state, and stop the loop. Never skip a story on your own: later stories may depend on it.

## P3 Phase QA (integration and regression)
Stories were each tested alone. Now test them together. Spawn **`qa-tester`** once on `phase/<n>`, with:
- story id `phase-<n>`, round 1;
- `files.txt` = `git diff --name-only main...phase/<n>`;
- the plan = this phase's story list and its acceptance criteria;
- the instruction: *"Phase-wide pass. Aim charters at how this phase's stories interact (e.g. adding bottles, then status changes, then search, filter, sort and analytics on the same shelf), and run every story's golden path across the full browser matrix. Re-run all earlier phases' e2e specs as the regression check."*

Its blockers and majors go through the `review-gate` skill, then up to 2 fix rounds on a `fix/phase-<n>-<slug>` branch, merged into `phase/<n>` after user approval. Same rules as a story.

## P4 Exit gate (all must hold)
1. Full `bin/check` green on `phase/<n>` locally, and in CI on the pushed branch.
2. **Traceability:** every story in this phase has every test name listed in section 6b, and each one exists and passes (`grep` the test names, then run them).
3. **Nothing left behind:** no `review_probe` / `review-probe` / `qa-probe` files, no `todo!()`, no `test.skip`.
4. The phase's own exit items from its harness paragraph are done (e.g. Phase 1's harness proofs, Phase 3's calibration pass).
5. Time budgets: `hyperfine 'bin/check --fast'` is still under 90s. If not, flag it (don't fail the phase), with the number.

## P5 PR to main
Ask the user before pushing. Then push `phase/<n>` and open one PR to `main` with:
- the stories and their acceptance-criteria tests;
- the gate results;
- the phase QA summary, including its **Not tested** list;
- open minors;
- the reminder that merging deploys to staging, and production needs a `v*` tag.

**The user merges it.** After the merge, check that `deploy.yml` went green and that staging `/up` returns 200.

## P6 Report → `docs/tech/phases/phase-<n>.md` (committed with the PR)
- **Stories:** the order they ran in, and the rounds each took.
- **Reviewer stats:** findings per reviewer (valid vs discarded), and any model step-ups (from `docs/tech/model-routing-log.md`).
- **Open minors and follow-ups.**
- **What phase QA didn't cover,** and why.
- **`bin/check` time,** before and after the phase.

## Phase 1 (scaffold: a checklist, not stories)
Phase 1 has no stories, so there's no story loop. Instead:
1. Make each bullet of the Phase 1 paragraph in `docs/tech/harness.md` a task in `plan.md`, with **a command that proves it's done** (e.g. `curl -fsS localhost:8000/up`, `gh run list --workflow check.yml -L1`). The first task is always "verify the scaffold assumptions" (`architecture.md` → Known risks). If one blocks deploys, stop and ask.
2. Work through them in order, running each proof. Show the user progress after each group.
3. Review: run the `security-reviewer` and `standards-reviewer` on the scaffold diff once, through `review-gate`. A 2-round cap, as for stories.
4. Then do P4 (including the two harness proofs: a deliberately broken commit is blocked by CI, and a broken deploy is rolled back in under 5 minutes) and P5. Phase 1 works on `main` directly only for the initial scaffold commit, because the repo is empty. Every later Phase 1 change goes through `phase/1`.
