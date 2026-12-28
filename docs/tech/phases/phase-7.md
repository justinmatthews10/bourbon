# Phase 7 report: friends

Built and reviewed on `phase/7`, approved by the user and merged into `develop`, all on 2026-12-28. Staging and the live site don't have it yet.

## Stories
| Story | What it adds | How it was built |
|---|---|---|
| Groundwork | Tables, who may see what of whom, addresses, an empty page, the test that no page tells a secret | alone, first |
| 8.5 | News: what friends added, rated, found or want, with a dot for something new | lane 4 |
| 8.1, 8.6 | A username and three switches; friends who own, tasted or want a whiskey, on its page | lane 1 |
| 8.2, 8.3 | Find, ask, accept, share link; remove, block | lane 2 |
| 8.4 | A friend's profile and stash | lane 3 |

## How the split worked
The four lanes ran side by side and merged without a conflict, and no file was changed by two of them. In Phase 4 the worst merge had
5 conflicts and 19 shared files. Lane 3 had to ask twice: it needed one more file (`src/stash/tastings.rs`), and how "In common" works
wasn't written down. The merge step needed one round of its own: helpers that two lanes had both written, and the test of the whole journey.

## How it is built
```
page (resources/js/pages/Friends) ─► address (src/routes/web.rs) ─► handler (src/http/handlers/friend_*.rs)
                                                                        │
                       tables friendships, blocks ◄─ src/friends/ ◄─────┘
                                                      access.rs decides who is a friend
```
- **One place decides.** `src/friends/access.rs` is the only code that can make a `Friend`, and everything that shows something of someone
  else needs one. It looks again on every page, so being removed, blocked or a switch that goes off counts from the next request.
- **One row per two people** in `friendships`, whoever asked. Both people are locked before anything between them changes
  (`src/friends/lock.rs`), so two taps at the same moment can't cross.
- **One stash page for both** (`resources/js/components/stash-browser.tsx`): your own and a friend's.
- **Following one tap:** you press Add in `components/add-friend.tsx` → `POST /friends/requests` → `handlers/friend_requests.rs` →
  `requests::ask` locks both of you, checks the block and the day limit, and saves the row → you go back to the same page, which now
  says Requested. The other person's next page has the dot.

## Reviews
One shared review of everything by five independent reviewers, then a second look at the fixes only.

| Reviewer | Round 1: blockers, majors, minors | Round 2, new: blockers, majors, minors |
|---|---|---|
| Security | 0, 1, 1 | 0, 0, 2 |
| Bugs | 0, 1, 3 | 0, 1, 1 |
| Browser QA | 1, 1, 1 | 0, 0, 2 |
| Design | 0, 1, 7 | 0, 0, 1 |
| Standards | 1, 2, 6 | 0, 0, 5 |

No finding was thrown out as wrong. The ones that mattered, all fixed:
- Back could still show a former friend's stash, and an open page of theirs blamed "our side".
- Almost 40 friend requests a day were possible instead of 20.
- A full page of news pushed the friend list 4 to 5 phone screens down.
- The browser tests need `psql`, which setup didn't mention, so a fresh computer would have failed.
- The limits against trying out usernames had no test. A friend's stash page and the "are you sure" question were copies.

Round 2's one major was a missing test for a wait between one and two hours. It's there now, and it notices the mistake.

**Nobody independent has looked at what changed after round 2:** a block that counts after being removed, the day limit over any 24 hours,
the username on an old settings form, and that last test. Each has its own tests. Seven mistakes planted in that code by hand, and the one
from round 2, were all caught.

Deliberate mistakes in the code: round 1 caught 59 of the 59 that compiled in `access.rs`, `requests.rs` and `blocks.rs` (17 were left out:
15 can't compile, and 2 had been caught in an earlier run). Round 2 caught 30 of 31, and the last one is caught now.
The open minors are in `../followups.md`.

## Checks
503 server tests and 765 browser tests pass, with every other step of `bin/check`. After that run only one server test and documents changed, and
`bin/check --fast` passed again. Every test named in `../harness.md` 6b for Phase 7 exists and passes.

`bin/check --fast` takes 16 to 48 seconds (3 runs, 27 on average). The budget is 90.

## Decided for now, not by the user
- **Block counts when the other one removed you a moment earlier.** Only for someone your page really showed you, so it can't be used to look up strangers.
- **A list of the requests you sent isn't in this phase.** It's in `../followups.md`.
- If you decline someone and later ask them, you're friends at once. Otherwise they could tell that you had said no.
- At most 20 new requests in any 24 hours, instead of the framework's limiter, which lets almost 40 through.
- "In common" is a filter on a friend's Owned and Tasted tabs, not one list of its own.
- After Back to a former friend's page: "That page isn't there for you anymore."
- The new rules in the terms, and the names nobody can pick as a username (`src/rules/username.rs`).
- Links at the top of Friends jump past the news.

## Weak spots
- On Back, a former friend's page can show for a moment, until the server answers. Without a connection it stays.
- Someone can guess that they were blocked: a username they knew isn't found anymore. That can't be hidden.
- Which pages are asked for again on Back is a short list in `lib/refresh-on-back.ts`. A new page has to be added by hand.
- Unblocking someone forgets that you declined them before.

## Not tested
- A real iPhone, its share menu, and a real screen reader.
- Signing up with Google through a share link.
- Merging a whiskey that a friend has, in the browser.
- Setting up the project on a computer that never had it.

## Before it goes live
- The user reads the new rules in the terms.
- The privacy page and the terms are dated December 28, 2026. Change that if they go out later.
- Try it on staging with two or three real people.
