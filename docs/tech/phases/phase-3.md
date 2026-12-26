# Phase 3 report: the bourbon catalog

Built 2026-12-26 on `phase/3`. Not merged into `develop` yet: that waits for approval. Not deployed: nothing is until the whole
app is done.

## Stories
| Story | What it adds | How it was built |
|---|---|---|
| Groundwork | Catalog tables, label rules, draft importer | first, alone |
| 2.1 | Search, the bourbon page, navigation, drawn bottles | side by side with A.1 |
| A.1 | Review queue: approve, edit, reject, merge | side by side with 2.1 |
| 2.5 | Add a missing bourbon | after both |
| 2.2 | Releases on the bourbon page (picking one is Phase 4) | with 2.5 |

## Reviews
Round 1 covered the groundwork, 2.1 and A.1. Round 2 covered its fixes, 2.5 and 2.2. No finding was discarded in round 1.

| Reviewer | Round 1 | Round 2 |
|---|---|---|
| Security | 2 minor | 2 minor |
| Bugs | 1 major, 3 minor | 2 major (missing tests), 1 minor |
| Standards | 3 major, 5 minor | 3 minor |
| Design | 2 major, 4 minor | 7 minor |
| Browser QA | 4 minor | 3 minor |

The one that mattered: merging could change how rare a release is. A release with no rarity of its own uses the bourbon's, so
moving it to another bourbon changed it. Now the old value is written on the release first (`src/catalog/merge.rs`).

Deliberately breaking the code to see if the tests notice was done only for merging, reviewing, deleting accounts and who can
see what: in round 1, 50 changes: 44 caught, 6 didn't compile, none missed. In round 2, on the suggestion code and the
changed merge and review code, 24 changes: 14 caught, 8 didn't compile, 2 missed. One of those got a test; the code behind the
other was simplified away.

The fixes made after round 2 are small and tested, but no independent reviewer has looked at them: two rounds is the limit.

## Checks
227 server tests and 150 browser tests pass, with every other step of `bin/check`. The steps were run side by side to save time.

## Not tested
- A real iPhone or a screen reader. Browser tests use the iPhone browser engine on the Mac.
- Real bourbon photos: none exist yet.
- A suggestion being sent at the same moment as an admin approves it, or as its sender deletes the account.
- 200% zoom and slow connections.
- "Two admins delete their accounts at once" was tried by hand on a running app, not in a lasting test.

## Open
- `../followups.md`, section "Phase 3", and "take an approved bourbon out of the catalog" under later phases.
- `calibrate-reviewers` (planting known mistakes to prove the reviewers catch them) is due after this phase and hasn't been run.
- Questions for the user: can people send a bourbon again after it was turned down (they can today), can people fix or withdraw a suggestion while it waits, and should the "This app doesn't do trading"
  joke on common bourbons stay?
