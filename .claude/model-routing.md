# Model routing - bourbon app defaults

Read by the user-level `model-router` skill. These rows override its general tiers in this project.

**Log:** `docs/tech/model-routing-log.md`

| Agent / node | Default | Raise to | When |
|---|---|---|---|
| `security-reviewer` | `opus` / `high` | `fable` | round 2 still disputed, or a finding on auth/upload is contested |
| `bug-reviewer` | `sonnet` / `high` | `opus` | story touches money, age, merges, deletes, concurrency, or round 1 missed a bug |
| `ux-reviewer` | `sonnet` / `medium` | `opus` | new page layout or a failed a11y fix |
| `qa-tester` | `sonnet` / `high` | `opus` | story touches money, age, merges, deletes; or round 1 QA missed a bug the gate or user later found |
| `standards-reviewer` | `haiku` / `medium` | `sonnet` | its findings were invalid, or the diff > 400 lines |
| N1 test plan, N2 build | main session | - | - |
| Searches / reading docs | `haiku` / `low` | `sonnet` | answer was wrong or incomplete |
| `calibrate-reviewers` | use the defaults above | - | calibration is what tells you whether a default is too low |

