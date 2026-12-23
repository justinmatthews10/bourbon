---
name: review-gate
description: Merge the JSON findings from the reviewer subagents for one story round, validate evidence, resolve conflicts by priority, and decide PASS or FAIL. Used by implement-story at node N5.
---

# Review gate

Input: `.graph/<id>/round-<n>/<area>.json` from each reviewer that ran. Each file must match `findings.schema.json` in this folder.
Output: `.graph/<id>/round-<n>/gate.json` and a short `gate.md`.

## 1. Validate
For each reviewer file:
- **Missing file or invalid JSON** → FAIL the gate with reason "reviewer <area> produced no valid report". Re-run that reviewer once, then escalate.
- Every reviewer must report its `machine_checks` (command, exit code, summary). A required check that didn't run → treat as failing.
- A finding with no `file` + `line` + `evidence` → **invalid**. List it under `discarded` with the reason. Don't act on it.
- A `bug` or `qa` finding marked blocker/major with no `proof` (a failing test command + output) → downgrade to `minor`, tag "unproven".
- A `qa` report with no "Not tested" section in `qa/report.md` → FAIL the gate with reason "QA coverage not stated".
- Verify each proof yourself: run its command. If the test passes (no bug), discard the finding as "proof did not reproduce".

## 2. Merge
- Remove duplicates (same file, overlapping lines, same problem). Keep the higher severity and both areas.
- **QA findings take the priority of their `qa_type`:** security-smoke → security; functional, performance → bugs; usability, accessibility, compatibility → UI/UX.
- **Conflicts** (one reviewer's fix would undo another's): resolve by priority, **security > bugs > UI/UX > standards > ease of development**. Record the decision under `conflicts`.
- Sort by severity, then priority.

## 3. Severity meanings
| Severity | Meaning | Examples |
|---|---|---|
| blocker | Exploitable, loses or leaks data, crashes, or fails an AC | IDOR, missing ownership scope, `unwrap()` panic on real input, upload accepts non-images, AC test missing |
| major | Real defect or violation users or developers will hit | WCAG 2.2 AA failure, missing error/empty state, no test for an edge case, migration not expand/contract safe, secret in logs |
| minor | Worth fixing, doesn't block | naming, small duplication, a heuristic nit |

## 4. Decide
**PASS** only if all three hold:
1. Every required machine check in every report has exit code 0. (Clippy, tests, semgrep, axe and the other tools are not negotiable.)
2. Zero blockers.
3. Zero majors, unless the user explicitly accepted a specific major (recorded in `accepted`).

Otherwise **FAIL**, with the list of findings to fix.

## 5. Write the outputs
`gate.json`:
```json
{ "story": "2.1", "round": 1, "decision": "FAIL",
  "machine_checks_failed": [], "to_fix": [ /* findings */ ], "minors_open": [],
  "discarded": [ { "finding": {}, "reason": "" } ], "conflicts": [], "accepted": [] }
```
`gate.md`: decision, counts per area and severity, then each finding to fix in one line (`[blocker][security] src/http/handlers/tastings/show.rs:42 - tasting fetched by id without user scope`).

Track reviewer quality across stories in `docs/tech/calibration-log.md` (findings discarded as invalid or not reproduced). A reviewer whose findings are often discarded needs its instructions tightened.
