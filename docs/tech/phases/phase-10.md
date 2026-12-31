# Phase 10 report: the friends redesign

Built and reviewed on `phase/10` on 2026-12-31, on top of `develop` at 6df8028. Not merged into `develop` yet: that waits for the user. Neither
staging nor the live site has it.

## Stories
| Story | What it adds | How it was built |
|---|---|---|
| Groundwork | Every address, one meaning for "you want" and "new to you", the header and menu of a friend's pages | alone, first |
| 8.13 | News: a friend's day in a few lines | lane 4 |
| 8.11, 8.12 | You and a friend; a friend's stats | lane 3 |
| 8.7, 8.8, 8.9 | Friends as cards; Add a friend, with the requests I sent; What friends see | lane 1 |
| 8.10, preview of 8.9 | A friend's stash with marks and chips; my own page as a friend sees it | lane 2 |

## How it is built
```
page (resources/js/pages/Friends) ─► address (src/routes/web.rs) ─► handler (src/http/handlers/friend_*.rs)
                                                                        │
   cards.rs  stash.rs  together.rs  stats.rs  feed.rs  (src/friends) ◄──┘
        └────────┴─────────┴───────────┴────────┴──► compare.rs   what "you want", "new to you", "both own" mean
                                               └───► access.rs    who is a friend, and what their switches allow
```
- **Following one tap:** on Robin's stash you open a bottle and press "Add to your wishlist" (`components/add-to-wishlist.tsx`) →
  `POST /catalog/{id}/shelf`, the same address as everywhere else → the wish is saved → the server sends you back to Robin's page, which
  is counted again: the bottle now has a bookmark, "You want" went up and "New to you" went down, and the details stay open. If Robin removed
  you a moment earlier, the way back is a 404, and `lib/already-gone.ts` brings you to Friends.
- **One meaning.** Cards, chips, marks and lists all ask `compare.rs`. A chip's number is what the list will have.
- **The preview is your own friend page**, by `access::as_friends_see`, which only takes the logged-in person.
- **News is put together in the database** (`feed.rs`), so a page of 30 lines never cuts one in half, and the dot asks the same question.

## Reviews
| Reviewer | Round 1: blockers, majors, minors | Round 2, new: blockers, majors, minors |
|---|---|---|
| Security | 0, 1, 1 | 0, 1, 1 |
| Bugs | 0, 1, 0 | 0, 0, 1 |
| Browser QA | 0, 3, 1 | 0, 0, 3 |
| Design | 1, 1, 3 | 0, 0, 2 |
| Standards | 0, 0, 9 | not needed |

Three were found by two reviewers. No finding was thrown out as wrong. The ones that mattered, all fixed:
- "Waiting for an answer" showed the username someone has now, also after they said no. A request now keeps the name it was sent to
  (`friendships.asked_username`, the phase's only change to the database).
- A request vanished when the other one blocked. It now stays, as declined.
- Because it stays, blocking a second time could tell what someone is called now. Found in round 2, fixed after it.
- Adding to the wishlist from the page of someone who isn't a friend anymore said it failed, and left their stash on the screen.
- Errors were hidden behind an open window; an unsaved switch was dropped on the way to the preview.

Deliberate mistakes in the code: 24 of 24 that compiled were caught in round 1, and 11 of 11 in round 2.
The open minors are in `../followups.md`.

The security reviewer looked at the fix from after round 2 once more, and it holds. The small change that keeps an error off the Close button has
a test, and nobody independent has looked at it.

## Checks
673 server tests and 1068 browser tests pass, with every other step of `bin/check` (7 minutes). After that run only this file changed. Every
test named in `../harness.md` 6b for Phase 10 exists and passes. `bin/check --fast` takes 28 seconds. The budget is 90.

## Decided for now, not by the user
- Requests from before this phase aren't in "Waiting for an answer", because nobody knows what the other one was called then. Search still takes them back.
- After unblocking someone who had asked, their request stays unanswered. If you then ask them, you're friends at once, as after a no.
- A friend who shares only a wishlist has the tabs Wishlist and "You and Lee". The drawing had none.
- The three switches still have a Save button, and ask before you leave without it.
- Whiskeys added on one day are one line, also when some were rated. Wishes have a line of their own.

## Weak spots
- "Today" in the news goes by UTC. In a US evening it can be a day ahead.
- Whoever finds someone's new username in search still sees that they asked them before. It was like this already.
- Many requests at once push the cards down.
- `compare.rs` decides a lot. A change there changes five pages.

## Not tested
- A real screen reader, a real phone, slow connections, and speed with very many friends or bottles. The number of questions to the database is
  tested for 1 and 30 friends.
- Lighthouse: it isn't installed in this project.
- News around midnight UTC.
- The old and new version side by side on one database. The new column only adds.
