# Phase 10 plan: the friends redesign

Stories 8.7 to 8.13 (`../product/story-map.md`), rules in `../product/decisions.md` M. The pages are the ones the user approved as drawings on 2026-12-31. Where a drawing and a rule differ, the rule wins.

```
             ┌─► Lane 1: 8.7, 8.8, 8.9 ──────┐
Groundwork ──┼─► Lane 2: 8.10 and the preview ┼─► merge 4, 3, 1, 2 ─► one shared review ─► fixes ─► exit gate
  (alone)    ├─► Lane 3: 8.11, 8.12 ─────────┤                        (all five at once)   (≤ 2 rounds)
             └─► Lane 4: 8.13 ───────────────┘
```

## What the groundwork made
- **Routes and handlers** for every new address, in the group where nothing is cached. No new address changes anything: adding to the wishlist is `POST /catalog/{product}/shelf` with `stay`, as in the stash.
- **`src/friends/compare.rs`**: `Overlap::between` (a condition on products), `counts` (all friends in one query), `marks`. Nothing else may say what "you want", "new to you" and "both own" mean.
- **`src/friends/profile.rs`**: the top of every page about one friend.
- **`access::as_friends_see`**: the only `Friend` that isn't someone else. It takes the logged-in person (`Authenticated<User>`), so it can't be asked about anyone.
- **`types/friends.ts`**: the data of every page. A server struct sends exactly these fields.
- **Components**: `FriendHeader` (with tabs and menu), `PersonMenu` (Remove and Block), `BackHeading`, `bottle-mark.tsx` (`MarkTag`, `MarkWords`, `MarkLegend`, `MarkedSlot`), `FriendWhiskey` (a row), `AddToWishlist`, `Icon`.
- **Back and former friends** (`refresh-on-back.ts`, `already-gone.ts`) know every new page.
- **`tests/friends_private.rs`** opens every new address.

The feed moved from `/friends` to `/friends/news` as it was, and `feed::latest` is empty. So browser tests that expect the feed on `/friends` fail until lane 4 moves them.

## Settled before the lanes start
**For everyone**
- Friend's name in short places is `firstName(name)`: "You and Robin", "Search Robin's shelf". Whole name in headings, questions and for screen readers.
- "Visible shelf" is approved whiskeys that are Owned or Tasted while the stash is shared. A stash whiskey's state comes from its shelf entry.
- "Latest rating" is by day tasted, then id (`tastings::latest_first`). A whiskey's flavors and note are those of that rating, not of all of them.
- Lists that stop somewhere say how many more. Equal ones go by name (`products.name_key`), then id.
- Stars from a rating of a whiskey that's on someone's wishlist now are part of the stash, so they need the stash switch.
- No page says a number of bottles of a friend, except the details, the list and "They have, you want", where today's stash already says "1 sealed, 1 open".
- Nothing is changed on a GET but `friends_seen_at`.

**Lane 1**
- The newest 4: by the day it came on the shelf or got a new bottle, as `ShelfSort::RecentlyAdded`, without finished bottles. One query for all friends (`row_number()`), and pictures loaded together.
- Accept, Decline and the menu fit on one row at 320px. The menu is `PersonMenu` without `isFriend`.
- "Waiting for an answer": newest request first, by the request's id. An answer changes neither the id nor the order. Nothing in the props says when it was answered.
- `friend-list.tsx` goes away. Its tests move to the menu and to "What friends see".
- The stash switch says: "What you own or tasted, with your stars, flavors and stats."
- The form for someone without a username stays as in 8.1: username and switches together. On "What friends see", the switches save with one button, as today, and the username has its own Change.
- The latest news on Friends is what `feed::latest` gives, drawn by `NewsLines`. Lane 1 only places it.

**Lane 2**
- The address says `compare=want`, `new` or `both`. `common` is gone, and an old link with it shows everything.
- One chip at a time, because no whiskey is in two of them. A chip's number is what the list would have with that chip instead of the one that's on. "You want" and "Both own" don't apply on Tasted, and none does on the wishlist or with a private stash. In a search each applies unless the state filter rules it out.
- My own stash looks and works as before. Its tests pass unchanged. What's different on a friend's page goes by `whose`.
- The preview: header without tabs and menu, banner, tabs of the shelf, search and filters. No sort, chips, marks or wishlist button. With the stash shared, the banner adds that friends also see stats made from it. Every link and form goes to `/friends/preview`.
- Turning the page, sorting, a chip and "Add to your wishlist" keep the place and what the details show.

**Lane 3**
- Limits: 5 in each list of whiskeys, 10 in "You both rated".
- "You both rated" needs a rating of mine, wherever the whiskey is on my shelf now, and the friend's whiskey on their visible shelf.
- "They want" is their approved wishlist. My side is Owned with a sealed or open bottle, and approved.
- Stats: flavors at most 8, distilleries at most 8, both with ties by name. A whiskey that was bought in ("sourced") counts under one name, as in `src/analytics/distilleries.rs`. With fewer than 3 visible whiskeys the page says there's too little to show yet.
- The numbers are worked out by hand in `friend-stats-expected.md` before the code.

**Lane 4**
- First put together what's about the same whiskey, friend and day: found beats added beats rated, and the stars go along. Then everything still "added" that day is one line. A found whiskey and one that was only rated have their own.
- Several ratings of one whiskey on a day are one line, with the latest of them.
- A wish isn't put together with the others. All of a day's wishes are one line, as before.
- A line stands where the newest thing in it does. Pages of 30 lines, 90 days, as before. The dot still asks the same `news` query.
- `feed::latest` gives 3 lines.

## Who owns which file
A lane that needs a change in someone else's file asks the main session. Each lane deletes its own old types at the end of `types/friends.ts`.

| Lane | Files |
|---|---|
| 1 | `src/friends/{cards,requests,blocks}.rs`, handlers `friends`, `friend_requests`, `friend_settings`, `friend_search`, `friend_removal`, `friend_blocks`, `profile`; pages `Friends/{Index,Find,Add,Sharing}`, `Profile/Show`, `Privacy`, `Terms`; `friend-list`, `friend-requests`, `friend-settings`, `add-friend`, `share-username`; `tests/friend_{requests,blocks,settings}.rs`, `tests/friends_cards.rs`; e2e `friends-page`, `friends-journey`, `privacy-and-terms`, `story-8-1-*`, `story-8-2-*`, `story-8-3-*`, `story-8-7-*`, `story-8-8-*`, `story-8-9-sharing` |
| 2 | `src/friends/stash.rs`, `src/stash/listing.rs`, handlers `friend_stash`, `friend_preview`, `shelf`, `shelf_sort`; pages `Friends/{Show,Preview}`; `stash-*`, `wishlist`, `match-count`, `clear-filters`, `search-box`; `lib/{stash,stash-*,shelf}.ts`; `tests/friend_stash.rs`; e2e `story-8-4-*`, `story-8-10-*`, `story-8-9-preview` |
| 3 | `src/friends/{together,stats}.rs`, their handlers and pages; `components/charts/*` (only so they can be used again); `tests/friends_{together,stats}.rs`; e2e `story-8-11-*`, `story-8-12-*`; `docs/tech/friend-stats-expected.md` |
| 4 | `src/friends/feed.rs`, handler `friend_news`; page `Friends/News`; `news-lines`, `friends-feed`; `tests/friends_feed.rs`; e2e `story-8-5-*`, `story-8-13-*` |
| Main session | everything the groundwork made, `web.rs`, both `mod.rs`, `tests/friends_private.rs`, `e2e/friends-support.ts`, the seeders, the other docs |
