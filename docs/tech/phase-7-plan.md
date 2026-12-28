# Phase 7 plan: friends

Stories 8.1 to 8.6 (`../product/story-map.md`), rules in `../product/decisions.md` M. Runs before Phase 6. The groundwork is built (2026-12-28).
P1 of `implement-phase` starts from this file: copy the graph and the table of files into `.graph/phase-7/plan.md`.

## The graph
```
             ┌─► Lane 1: 8.1 ─► 8.6 ─► privacy page ─┐
Groundwork ──┼─► Lane 2: 8.2 ─► 8.3 ─────────────────┼─► merge ─► one shared review ─► fixes ─► exit gate
  (alone)    ├─► Lane 3: 8.4 ────────────────────────┤   (4, 1,    (all reviewers       (≤ 2
             └─► Lane 4: 8.5 ────────────────────────┘    2, 3)     at once)            rounds)
```
Story by story, the chain would be 8.1 → 8.2 → 8.3 → then 8.4, 8.5 and 8.6: four steps and at least two reviews. With the
groundwork below, no lane reads code another lane writes. That leaves two build steps, one review, and no separate phase-wide QA,
because there is one batch (`implement-phase`, Working in parallel, 5). Four lanes is the limit for this Mac.

- **8.3 to 8.6 don't wait for 8.2:** tests and demo data make friendships directly (`befriend`), without its pages.
- **Lanes 2 and 3 are the longest**, so they get nothing extra. Lane 1 takes 8.6 because 8.1 is small.
- **If only three builders run:** lane 4 follows lane 1. Lanes 2 and 3 still start first.

## What earlier phases taught
From the 43 merges since 2026-12-25, done over again with `git merge-tree` to see where Git couldn't combine the two sides:

| File | Conflicts | Changed on both sides | Now |
|---|---|---|---|
| `src/routes/web.rs` | 5 | 7 | every route is in the groundwork |
| `src/http/handlers/mod.rs` | 2 | 5 | every module is in the groundwork |
| `src/models/user.rs` | 2 | 2 | all new columns are in the groundwork |
| `e2e/support.ts` | 0 | 4 | friends helpers get their own file |
| `tests/common/mod.rs` | 1 | 3 | the same |
| bourbon page (`Catalog/Show.tsx`, `catalog.rs`) | 1 each | 1 each | a slot made in the groundwork |
| stash page (`Shelf/Index.tsx`) | 1 | 2 | lane 3 only |

Bottles and tastings in Phase 4 were built side by side on the same page: both had changed 19 of the same files, and 5 conflicted. Changes to the same
file that Git combines without a word are the riskier kind, because nobody looks at them. So each file has one owner here.

## Groundwork (alone, first)
Builds no feature. It makes every shared change once, and leaves each lane its own empty files to fill.

1. **Tables** (one new migration each), all safe for the version that is live (`build-story`, expand/contract):
   - `users`: `username` (nullable, 20), `shares_stash` (default true), `shares_wishlist` (default true), `shares_notes` (default false),
     `friends_seen_at` (nullable). Unique index on `lower(username)`, and a check on its form.
   - `friendships`: `low_user_id`, `high_user_id`, `asked_by`, `state` (waiting, accepted, declined), `taken_back` (default false), timestamps.
     Unique pair, `low < high`, `asked_by` is one of the two. Both people cascade on delete.
   - `blocks`: `user_id`, `blocked_id`, unique together, not the same person. Both cascade on delete.
2. **`src/friends/access.rs`, the one place that decides.** `friend(viewer, id)` gives a `Friend` or a 404, `friends(viewer)` gives all of them.
   Only this file can make a `Friend`; it holds the id, username, name and the three switches. Everything that reads another person's
   things takes a `Friend`, never a `User`. `User` serializes its email, so it never goes to a page for someone else.
3. **All routes and handler modules**, answering 404 until their lane fills them (no `todo!()`: Clippy denies it, and so does the exit gate).
4. **Slots with a fixed shape**, empty for now: the parts of the Friends page, `friends-on-bourbon.tsx` below the tastings on the bourbon page with its
   `friends` prop, and the `friends_news` shared prop for the dot (`requests::any_waiting || feed::any_new`).
5. **Navigation**: Friends between Catalog and For you, with the dot. Check four places at 320px.
6. **`resources/js/types/friends.ts`**: the props of every slot and page, agreed before the lanes start.
7. **Test and demo helpers**: `befriend(a, b)`, `with_username`, and three demo friends. Not `demo2`: the ownership tests need them to stay a stranger.
8. **`tests/friends_private.rs`**: opens every friend page as a friend, a stranger, someone waiting, a former friend and someone blocked. The friend being looked at
   has a price, store, note, email and unapproved whiskey with unmistakable values, and none of those may be anywhere in the answer. The note may appear once it's shared.
   A 404 from an unfilled page passes for now. After the last merge the main session takes that exception out.

**Done when** `bin/check` is green and the app looks the same as before, except for the Friends page saying "No friends here yet."

| Address | Lane |
|---|---|
| `GET /friends` | groundwork, from parts of lanes 1, 2 and 4 |
| `PUT /friends/settings` (username and switches) | 1 |
| `GET /add/{username}` | 2 |
| `GET /friends/find?q=` | 2 |
| `POST /friends/requests`, `PUT` and `DELETE /friends/requests/{id}` | 2 |
| `DELETE /friends/{id}` | 2 |
| `POST /friends/blocks`, `DELETE /friends/blocks/{id}` | 2 |
| `GET /friends/{id}`, `PUT /friends/{id}/sort` | 3 |

Every change goes in the `only_the_person_shown` group, and every page in the `never_cached` one, as for the stash.

## Who owns which file
One owner each. A lane that needs a change in someone else's file stops and asks the main session, which makes it on `phase/7` for everyone.
Files marked + are new. The groundwork makes an empty version of every file it connects (handlers, slots, `requests.rs`, `feed.rs`, `on_bourbon.rs`);
from then on it belongs to its lane.

<!-- lanes:start -->
**Groundwork**
- `src/routes/web.rs`
- `src/http/handlers/mod.rs`
- `src/http/handlers/friends.rs` +
- `src/http/handlers/catalog.rs`
- `src/http/middleware/handle_inertia_requests.rs`
- `src/lib.rs`
- `src/models/mod.rs`
- `src/models/user.rs`
- `src/models/friendship.rs` +
- `src/models/block.rs` +
- `src/friends/mod.rs` +
- `src/friends/access.rs` +
- `database/seeders/mod.rs`
- `database/seeders/friends.rs` +
- `tests/common/mod.rs`
- `tests/common/friends.rs` +
- `tests/friends_private.rs` +
- `e2e/friends-support.ts` +
- `e2e/friends-page.spec.ts` +
- `e2e/friends-journey.spec.ts` + (after the merges)
- `e2e/story-6-2-coming-soon.spec.ts` (lists the places in the navigation)
- `.env.example`
- `database/seeders/stash.rs`
- `resources/js/types/friends.ts` +
- `resources/js/types/index.ts`
- `resources/js/components/main-nav.tsx`
- `resources/js/pages/Catalog/Show.tsx`
- `resources/js/pages/Friends/Index.tsx` +
- `resources/js/pages/Profile/Delete.tsx` (after lane 1: what else is deleted)

**Lane 1: 8.1, then 8.6, then the privacy page**
- `src/http/handlers/friend_settings.rs` +
- `src/http/handlers/profile.rs`
- `src/rules/mod.rs`
- `src/rules/username.rs` +
- `src/friends/on_bourbon.rs` +
- `resources/js/components/friend-settings.tsx` +
- `resources/js/components/friends-on-bourbon.tsx` +
- `resources/js/pages/Profile/Show.tsx`
- `resources/js/pages/Privacy.tsx`
- `resources/js/pages/Terms.tsx`
- `tests/friend_settings.rs` +
- `tests/friends_on_bourbon.rs` +
- `e2e/story-8-1-username.spec.ts` +
- `e2e/story-8-6-friends-on-a-whiskey.spec.ts` +
- `e2e/privacy-and-terms.spec.ts`

**Lane 2: 8.2, then 8.3**
- `src/friends/requests.rs` +
- `src/friends/blocks.rs` +
- `src/friends/lock.rs` +
- `src/http/handlers/friend_requests.rs` +
- `src/http/handlers/friend_search.rs` +
- `src/http/handlers/friend_removal.rs` +
- `src/http/handlers/friend_blocks.rs` +
- `src/http/handlers/registration.rs`
- `src/http/handlers/google_registration.rs`
- `resources/js/components/add-friend.tsx` +
- `resources/js/components/friend-requests.tsx` +
- `resources/js/components/friend-list.tsx` +
- `resources/js/components/share-username.tsx` +
- `resources/js/pages/Friends/Add.tsx` +
- `resources/js/pages/Friends/Find.tsx` +
- `tests/friend_requests.rs` +
- `tests/friend_blocks.rs` +
- `e2e/story-8-2-add-a-friend.spec.ts` +
- `e2e/story-8-3-remove-and-block.spec.ts` +

**Lane 3: 8.4**
- `src/friends/stash.rs` +
- `src/http/handlers/friend_stash.rs` +
- `src/stash/listing.rs`
- `src/stash/lines.rs`
- `src/stash/tastings.rs` (only `latest_stars`, which takes an id instead of a `User`)
- `src/stash/mod.rs`
- `src/http/handlers/shelf.rs`
- `src/http/handlers/shelf_sort.rs`
- `resources/js/pages/Friends/Show.tsx` +
- `resources/js/pages/Shelf/Index.tsx`
- `resources/js/lib/stash.ts`
- `resources/js/lib/shelf.ts`
- `resources/js/lib/stash-wanted.ts`
- `resources/js/lib/stash-details.ts`
- `resources/js/components/stash-list.tsx`
- `resources/js/components/stash-grid.tsx`
- `resources/js/components/stash-details.tsx`
- `resources/js/components/stash-search-results.tsx`
- `resources/js/components/stash-sort.tsx`
- `resources/js/components/stash-filters.tsx`
- `resources/js/components/clear-filters.tsx`
- `resources/js/components/match-count.tsx`
- `resources/js/components/wishlist.tsx`
- `tests/friend_stash.rs` +
- `e2e/story-8-4-friends-stash.spec.ts` +

**Lane 4: 8.5**
- `src/friends/feed.rs` +
- `resources/js/components/friends-feed.tsx` +
- `tests/friends_feed.rs` +
- `e2e/story-8-5-feed.spec.ts` +
<!-- lanes:end -->

**Before each merge**, compare `git diff --name-only phase/7...<branch>` with the lane's list. A file outside it is looked at first, not merged on trust.
New migrations belong to the groundwork only, so their order never depends on who finishes first.

## Settled before the lanes start
These touch more than one lane, or are easy to get wrong.

**Requests (lane 2)**
- One row per pair, whoever asks. Asking someone who is waiting for my answer accepts. Asking twice changes nothing.
- Taking back a waiting request deletes the row. Taking back a declined one sets `taken_back`, so the person who asked sees Add again and, after asking
  again, Requested, while the other person sees nothing. If the one who declined asks, both asked, so they're friends at once. If it was taken back
  by then, the row becomes a fresh request from them.
- Only the person who was asked can accept or decline; only the one who asked can take it back. Anything else is a 404.
- Removing a friend deletes the row. Blocking deletes it too, in the same transaction.
- Every change locks both people's rows, the lower id first (`src/friends/lock.rs`, after the model of `src/stash/lock.rs`), and runs with
  `db::transaction_with_attempts(3, …)`: deleting an account locks people in another order (`src/actions/accounts.rs`).
- Requests per day are counted in the cache, not from rows, because taking one back deletes it. The framework's rate limiter hands one back every 72 minutes,
  so almost 40 would fit in a day.

**Search and links (lanes 1 and 2)**
- Compare in lower case with the framework's `starts_with`. It escapes `_`, which is allowed in a username and means "any letter" in a plain `like`.
- Leave out myself and anyone blocked in either direction.
- `GET /add/{username}` is behind `Authenticate`, which remembers the address. Logging in already returns there. Both sign-ups go to the stash today
  (`registration.rs`, `google_registration.rs`) and change to `Redirect::intended`. The login page is the same for every username, so a guest learns nothing.
- Someone without a username sees lane 1's settings form on that page. Saving uses `Redirect::back`, so they stay there.
- Reserved: names that look like the app or its owner (admin, support, bourbon_rack and so on), in `src/rules/username.rs`.

**A friend's stash (lane 3)**
- `src/stash/listing.rs` uses one `User` as owner and as viewer. Split them: whose shelf, whose sort, and what may be asked. My own stash keeps its behavior and all its
  tests unchanged; run those first and after every step.
- For a friend: approved whiskeys only, and `Product::visible_to` doesn't do that for the owner's own suggestions. No finished bottles in counts, filters, choices or search,
  on the server (`means_finished`) and in the browser (`meansFinished`). No bottle ids (`next_to_open`, `next_to_finish`).
- `/shelf` is written into `stash.ts`, `stash-wanted.ts` and `stash-sort.tsx`. Make the address an argument. The grid's sheet, the list and the wishlist show `StashActions`: leave those out for a friend.
- "Your rating" and "On your wishlist" are written into the list, the details, the search results and `lib/shelf.ts`. A friend's stash says "Their". Their photo is always `null`.
- A switched-off tab asked for by address is the same as no tab: the first one that's shared, or the "keeps it private" text.

**The feed (lane 4)**
- Read from `tastings`, `bottles` and `shelf_entries` by `created_at`. No events table: undo, removal and merging are then right by themselves.
- "Found": the friend's first bottle of a whiskey whose entry has `state_before_bottles = 'wishlist'`. It gets a line of its own, outside the day's group. With the wishlist switched off it is an ordinary "added", so the word gives nothing away.
- Moving a tasted whiskey to the wishlist doesn't make news: its entry keeps its old `created_at`. Accepted.
- One query for all friends, not one per friend. Opening Friends sets `friends_seen_at`; loading any other page only asks whether there is something newer.

## Settled while building the groundwork
Found against the real code. The types file and the empty server files already have these shapes.

**For everyone**
- `Friend` can be sent to a page as it is: id, name and username. Its switches never leave the server. `shares_notes()` is only true when the stash is shared too, because a note belongs to a rating.
- Friends see a whiskey's state from its shelf entry. With the stash off: no Owned, no Tasted, no stars, no flavors, no notes, no ratings in the feed. With the wishlist off, a whiskey on it isn't mentioned at all, even if it was rated once. With only the wishlist on, it shows without stars.
- Browser tests make friendships with `e2e/friends-support.ts`, which writes to the test database with `psql`. The seeded friends of `demo` are to look at, never to change.
- The routes also limit people per minute: 60 searches or opened share links, 30 saved settings, 30 requests.
- `friends_news` is worked out after the page's own work, so opening Friends takes the dot away on that same page.

**Requests, search and blocks (lane 2)**
- `POST /friends/requests` takes a `username`. Search shows nobody's id, only the request's own.
- `PUT /friends/requests/{id}` takes `answer`: `accept` or `decline`. `DELETE` takes the request back.
- `POST /friends/blocks` takes `person`, an id. It has to be a friend, or someone who asked: anyone else is a 404, unless the page
  sends back the sealed proof (`Shown`) that it had this person as one of those. So a block counts when the other one ended it a moment earlier.
- The database refuses `taken_back` on anything but a declined row.
- `GET /add/{username}` is `friend_requests::create`.

**The feed (lane 4)**
- A page number of its own, `?page=`, 30 lines a page.
- Finished bottles don't count, as everywhere else: neither in "added 24 bottles" nor for "found". A line without anything left is gone.
- Lines carry the day, not the time.

**A friend's stash (lane 3)**
- "In common" is a filter like the others: it narrows the Owned or Tasted tab, or a search. Not on the wishlist, and not with the stash off. The numbers on the tabs stay the full ones.
- On their side it goes by the state friends see. On my side a rating of mine counts too, even if I moved the whiskey to my wishlist since.
- With only the wishlist shared, nothing hints at ratings or bottles: no such filters, and a sort by rating or open bottles goes by name.
- "Recently added" doesn't look at a friend's finished bottles.

**On a whiskey's page (lane 1)**
- The note is the one written with their latest rating, next to its stars.

## What every builder gets
The shared brief (`.graph/phase-2/builder-brief.md` is the model) plus: its lane's list of files, its stories, "Settled before the lanes start", and the types file. Then:
```
bin/worktree 8.1 story/8.1-username       8021 phase/7
bin/worktree 8.2 story/8.2-add-a-friend   8022 phase/7
bin/worktree 8.4 story/8.4-friends-stash  8023 phase/7
bin/worktree 8.5 story/8.5-feed           8024 phase/7
```
- Lanes 1 and 2 make one commit per story, so a problem in the second doesn't hold up the first.
- While building, a lane runs `bin/check --fast` and only its own browser tests. Four full runs at once would slow each other down.
- Server tests run inside one transaction, so they can't show two people acting at the same moment (`followups.md`). Two people asking each other at once, and blocking during an accept, are browser tests.

## Merge and review
1. Merge lanes 4, 1, 2, 3: smallest first, and the one that changes existing stash code last. Fast check after each, the full `bin/check` after the last.
2. The main session takes the exception for 404s out of `tests/friends_private.rs`, and writes the one browser test that needs two lanes: open a share link as a guest,
   sign up, pick a username (lane 1), press Add (lane 2), and be accepted.
3. One review of the whole batch, all five reviewers at once. Models by `.claude/model-routing.md`: bugs and QA on `opus` (deleting, two people at once), design on `opus`
   (new pages), standards on `sonnet` (over 400 lines), security as always.
4. **Aim QA at:** what a former friend still sees through Back or an open tab; two people pressing at the same moment; switching something off while a friend is looking at it.
5. Deliberate mistakes in the code (`cargo-mutants`) on `src/friends/access.rs`, `requests.rs` and `blocks.rs` only.

## How we know the split worked
- No merge between lanes conflicts, and no file was changed by two of them. In Phase 4's worst merge that was 5 and 19.
- No lane waited for another. If one had to, write in the phase report which file or decision was missing here.
- `sec_friends_every_page_keeps_secrets` passes on every page without the exception.

## Before it goes live
- The release label fix comes first (stopping point of 2026-12-27).
- The privacy page and terms go out in the same release, with a new date.
- Try it on staging with two or three real people.
