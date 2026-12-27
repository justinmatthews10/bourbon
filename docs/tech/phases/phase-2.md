# Phase 2 report: accounts

Finished 2026-12-26 on `phase/2`. Not deployed: nothing is until the whole app is done.

## Stories
| Story | What it adds | Review rounds |
|---|---|---|
| 0.1 | Sign up (21+), log in, log out | 2 |
| 0.2 | Google login, with the date of birth step | 1 alone, then with the group |
| A.0 | `user:promote-admin` and the admin area | with the group |
| 0.3 | Rename, delete account | with the group |
| 0.4 | Reset a forgotten password by email | with the group |

A.0, 0.3 and 0.4 were built side by side, then reviewed together with 0.2's fixes.

## Reviews of the group
| Reviewer | Round 1 | Round 2 |
|---|---|---|
| Security | 1 major, 2 minor | clean |
| Bugs | 1 blocker, 1 major, 2 minor | 2 minor |
| Standards | 2 major, 9 minor | 2 minor |
| Design | 4 major, 4 minor | 2 minor |
| Browser QA | 1 blocker, 2 major, 2 minor | 2 minor |

The one that mattered: an old tab could rename or delete whichever account was logged in later. Forms that change or delete an
account now send the email they showed, and the server stops if it differs (`profile::is_account_shown`).

## Checks
116 server tests and 84 browser tests pass. `bin/check --fast` takes about 6 s warm (budget 90 s).
Two planned 0.3 tests wait for the tables they need: `story_0_3_keeps_approved_submissions` (Phase 3) and
`story_0_3_deletes_everything_incl_r2` (Phase 4).

## Not tested
- The return to the delete page through real Google login, and linking Google to an existing password account.
- Real email delivery.
- A real iPhone, real Safari, a real screen reader.
- HTTPS and the real hosting proxy.

## Open
`../followups.md` (small items and decisions) and `../before-production.md` (email, Google and hosting settings).
**Before Phase 4:** the Back button can show the last page after a session ends (0.1, BUG-7).
