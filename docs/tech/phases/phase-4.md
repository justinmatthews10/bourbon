# Phase 4 report: your stash

Built 2026-12-26 and 2026-12-27 on `phase/4`. Waiting for the user's approval; not merged into `develop`, not pushed, not deployed.

## Stories
| Story | What it adds | How it was built |
|---|---|---|
| Groundwork | Stash tables, bottle rules, one lock per person | first, alone |
| 2.1, 2.3, 2.4, 2.7, 2.8 | Add bottles, open, finish, undo, move between lists, fix mistakes | side by side with tastings |
| 3.1 to 3.4 | Stars, notes, flavors, several tastings, fixing them | side by side with bottles |
| 2.6 | One photo of your own per bottle | after review round 1 |
| 1.1 to 1.3 | Search, filters, sorting, grid, sidebar on wide screens | with 2.6 |
| Catalog | 50 real bourbons, approved by the user, and `catalog:approve` to load them | alongside |

## Reviews
Round 1 covered the groundwork, bottles and tastings. Round 2 covered its fixes, photos, the stash page and the catalog command,
and was also the phase-wide browser pass. Both rounds failed the gate; all blockers and majors were fixed.

| Reviewer | New majors, round 2 | New minors, round 2 |
|---|---|---|
| Security | 0 | 1 |
| Bugs | 3 (one about missing tests) | 3 |
| Browser QA | 3 | 3 |
| Design | 1 | 8 |
| Standards | 1 | 3 |

The ones that mattered in round 2: on a computer the grid could change the wrong bottle; an old tab could save over newer changes;
"Leave anyway" could still replace a photo; Back showed outdated lists.

Deliberately breaking the code to see if the tests notice was done on the risky parts only: 123 of 125 caught in round 1; 104 of the
108 that compiled in round 2. Three of those four are now caught or the dead code is gone; a browser test covers the fourth.

Round 3 was an extra, short round on only the round 2 fixes, approved by the user on 2026-12-27. Bugs and browser QA confirmed the
round 2 findings they rechecked as fixed, and found three new majors, all fixed: after two refusals in a row a form could never be saved; a bottle button
threw away a search or filter that was still loading; a missing photo test.

**The round 3 fixes have not been looked at by an independent reviewer.** The reviewers' own failing tests were run again on them.

## Checks
389 server tests and 555 browser tests pass, with every other step of `bin/check`. Every test named in `../harness.md` 6b exists.
With 500 bourbons on a development build, a search took 0.44 seconds from typing to the result.

## Decided for now, not by the user
Chosen by the project coordinator on 2026-12-27; the user's answer wins (`../../product/decisions.md` K):
- "Recently added" sorts by the day something was added, not the purchase date.
- No "/" shortcut for the search box.

Also a default until the user says otherwise: taking away the only rating of a bourbon without bottles leaves it under Tasted.

## Limits
- Adding and rating share 60 a minute and 1,000 a day per person.
- Photos aren't in the nightly backups (the user's decision).
- A photo needs storage that isn't set up online yet, so the photo buttons stay hidden there (`../before-production.md`).

## Not tested
- A real iPhone, real Safari, a real screen reader or a real camera, including iPhone HEIC photos.
- Real hosting and real photo storage (R2), and GitHub's storage step in `check.yml`.
- Storage being down while photos are deleted, in a browser. Server tests cover the retry.
- Many people using it at once.
- None of the 50 bourbons was compared with the government label registry. Weakest facts: George T. Stagg, Rock Hill Farms, Benchmark.

## Open
- `../followups.md`, section "Phase 4".
- Questions for the user: should searching "weller" find a name spelled "Wéller" (today it doesn't; no bourbon in the catalog has such a name),
  and should Save wait for a photo that is still being sent (today it asks "Leave anyway?").
- Another question for the user: text typed in a bottle form or a new rating is gone after leaving the page, without a warning. Should the
  app ask first? (Suggested: yes, after this phase.)
- "Open first" puts bourbons with both an open and a sealed bottle before those with only an open one. Nobody decided that.
- `calibrate-reviewers` still hasn't been run; the user was told it's postponed.
