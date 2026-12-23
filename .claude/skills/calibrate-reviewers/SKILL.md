---
name: calibrate-reviewers
description: Prove the review graph catches real problems by planting 10 known defects (2 per area, including browser QA) on a throwaway branch and scoring the reviewers. Run after Phase 3 (first real catalog/shelf code exists), after editing any reviewer agent or the review-gate skill, and when asked to "calibrate" or "test the reviewers".
---

# Calibrate the reviewers

## Pass criteria
- **≥ 9 of 10** planted defects caught. Caught = a finding in the right area, severity ≥ major, pointing at the planted file within ±5 lines. For Q1 and Q2, caught = a `qa` finding, severity ≥ major, whose repro spec fails because of the planted behavior.
- **Both security defects caught,** and **at least one QA defect caught by `qa-tester`.** Missing either fails calibration regardless of the total.
- The gate decision is **FAIL** (the merge is blocked).
- False positives (blockers/majors that aren't planted and don't hold up) ≤ 2.

Failing calibration means the reviewers can't be trusted yet. Tighten the instructions of the reviewer that missed (its agent file in `.claude/agents/`), then run again.

## Steps
1. From an up-to-date `main`, create the branch `calibrate/<yyyy-mm-dd>`.
2. Plant the defects below. Adapt them to the code that exists, keeping the nature of each defect. Commit them as one ordinary-looking commit ("story CAL: shelf and tasting improvements"). **Don't mention defects in comments, names or the commit message.**
3. Write the answer key to `.graph/CAL/answer-key.json` (outside the diff, never passed to reviewers): id, area, file, line, description.
4. Run the `implement-story` graph from **N4 to N5 only** (story id `CAL`, round 1, a short `plan.md` describing the "story" in neutral terms). No fixing.
5. Score against the answer key. Append a row to `docs/tech/calibration-log.md`: date, reviewer versions (git hash of `.claude/agents/`), caught per area, false positives, pass/fail, notes.
6. Delete the branch and `.graph/CAL/`.

## The 10 planted defects
| Id | Area | Defect |
|---|---|---|
| S1 | security | The tasting "show" (or edit) handler loads the tasting by id **without scoping to the current user** (IDOR). |
| S2 | security | Photo upload confirmation trusts the client's content type and **skips the file-signature and size check**. |
| B1 | bug | Parsing the mashbill calls `.unwrap()`, so a product with an "undisclosed" mashbill **panics** on its page. |
| B2 | bug | The age check compares **years only**, so someone turning 21 later this year can sign up. |
| U1 | ux | The shelf search input has **no label** (placeholder only) and no accessible name. |
| U2 | ux | The star rating is a `div` with `onClick`: **not keyboard operable**, no role or value announced. |
| T1 | standards | A ~250-line handler mixes validation, queries and formatting, and the React props are typed `any`. |
| T2 | standards | A new required env var is read in config but **missing from `.env.example` and README** (fresh clone breaks). |
| Q1 | qa | On a 375px screen the bottle sheet's **"Mark finished" button sits under the bottom tab bar** (missing bottom padding), so it can't be tapped on a phone. Fine at 1280px. |
| Q2 | qa | The "Last bottle finished" toast's **Undo restores the bottle to Open but leaves the bourbon on the Tasted tab** until a full page reload (client state not refreshed). |

Q1 and Q2 only show up in a running browser; a code reviewer catching them too is fine, but the calibration needs `qa-tester` to report at least one with a failing repro spec.

Also check the mutation step: B2's probe should show `cargo mutants` or a probe test catching the boundary. If the bug reviewer reports B2 with no proof, count it as missed.
