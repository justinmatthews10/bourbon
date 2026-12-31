# Follow-ups
Known open items the user accepted, so nothing gets forgotten. Delete a line when it's fixed.

## Story 0.1 (accepted 2026-12-26, merged after review round 2)
**Small**
- [ ] One visitor guessing for about 29 minutes can use up an account's 100 tries an hour and keep its owner from logging in on a new device. Fix: an hourly limit per visitor and account (about 20), checked first. (SEC-6)
- [ ] "Couldn't reach Bourbon" can be above the visible area on short or zoomed screens. Fix: put it directly above the submit button. (UX-7, QA-7)
- [ ] The focus ring on a field with an error is faint. (UX-8)
- [ ] Keyboard focus leaves the submit button when a request fails. (UX-9)
- [ ] The connection message on the stash page touches the heading. (UX-11)
- [ ] Passwords over 72 bytes get "72 bytes" instead of the 64-character message. (QA-5)
- [ ] When the database is down, a page load shows a bare "500 Server Error" with no link. (QA-8)

**To decide**
- Is a 64-character password maximum right? The docs only give the minimum.
- Is an email without a dot, like `a@b`, acceptable?

**Check on real devices before friends join:** iPhone Safari (date picker, on-screen keyboard), a screen reader, and login limits behind the real proxy.

## Stories 0.2, 0.3, 0.4 and A.0 (combined review, 2026-12-26)
**Small**
- [ ] "Log out and continue" on the delete page lands on a login page that doesn't repeat what to do. (UX-5)
- [ ] Leaving "Log out and continue" halfway sends the next login to the delete page, even if it's someone else. Nothing is deleted without the usual checks. (QA-4)
- [ ] Saving a form after the session ended goes to the login page without saying why. (UX-7)
- [ ] A reset form left open while another tab logs in: a typing mistake there can lead to another page without a message. Nothing changes. (BUG-5)
- [ ] Saving an empty name from an old tab doesn't mention that the account changed. Nothing changes. (BUG-6)
- [ ] Saving your name twice in a row gives no second confirmation. (QA-10)
- [ ] `tests/password_reset.rs` is over the 400-line guide. (STD-15)
- [ ] The name and email rules are written out in more than one form. (STD-9)
- [ ] Two rules for linking a Google login are in the handler, not in the `User` model. (STD-1)

**To decide**
- Email people when their password is reset or Google is linked, so they notice if it wasn't them? (SEC-6)
- Remove the Google login when a password is reset on an address Google doesn't run? It matters only if a work address passes to someone else. (SEC-7)

## Phase 3: catalog (combined review, 2026-12-26)
**Small**
- [ ] On the review page, Reject, Merge and leaving the page drop unsaved edits without asking. The page only says so. (UX-3)
- [ ] Approving with basic mistakes shows the missing style and rarity only after those are fixed. (UX-4)
- [ ] Where an entry came from is loose text between server and page, not a fixed set of choices. (STD-4)
- [ ] One catalog browser test waits a fixed 600ms. (STD-5)
- [ ] A few functions and test files are over the size guides. (STD-7)
- [ ] The text link style and the page-number controls are written out in several pages. (STD-8)
- [ ] An impossibly large number typed into an admin page's address gives an error page instead of "not found". (BUG-3)
- [ ] When two admins edit the same entry, the second one's typed text is replaced by the saved version. (QA question)
- [ ] The limit of 20 waiting suggestions is per account, so someone who makes new accounts can fill the review queue. Nothing leaks. Look at it again when sign-up confirms emails, or if it happens. (SEC-4)
- [ ] Sending a bourbon again after it was turned down works, but the person isn't reminded of the earlier answer. (UX-9, QA-6)
- [ ] If an admin corrects the name of a waiting suggestion without approving it, its sender can send the first name again and make a second entry. (QA-7)
- [ ] The number limits (proof, age, grains) are written in both the importer and the review form. (STD-2)

**Good to know:** the server tests run each test inside one transaction, so they can't show what happens when two people act at
the same moment. Test that in the browser tests. "Two admins delete their accounts at once" was tried by hand on a running
app (SEC-2): one always stayed, and both went once the lock was taken out.

## Phase 4
- **One Clippy check is switched off on purpose,** at `is_first_tab` in `src/stash/listing.rs`: it asks for a copy where serde always hands over a reference. Take it out when serde no longer needs that (STD-10).
- **Back before a tab has loaded anything new** can still show the last person's page after the session ended or changed in another tab. The tab doesn't know yet. Closing it means tabs telling each other about logins and logouts (2026-12-26, found while fixing the Back button).
- **Watch:** the typed-address test in `e2e/story-0-1-back-other-person.spec.ts` failed once in WebKit (a heading wasn't found) and then passed over 100 repeats. No cause found.

- [ ] On a small phone, the tab bar partly covers a button at some scroll positions. A short scroll shows it, and what has keyboard focus is never covered. (UX-9)
- [ ] A few functions are over the size guide of about 60 lines: `Actions` in `bottle-row.tsx`, `ConfirmRemove`, `usePhotoUpload`, `ShelfIndex` and `BottlesEdit`. (STD-9)
- [ ] Leaving a half-filled bottle or rating form asks first (`resources/js/lib/ask-before-leaving.ts`): by a link, Back, reloading or closing the tab. Two ways out still don't ask:
  Cancel on a new rating, and Back inside the app in a browser that can't tell where Back came from (mostly ones from before 2026). Try Back and the swipe on a real iPhone.
- [ ] Each of the 44 files in `tests/` builds its own copy of the app (about 150 MB each), which filled GitHub's disk on 2026-12-27. `check.yml` now
  makes room first. Building them as one test program would save the space and time, here and on GitHub.
- [ ] **Turn the browser tests back on in GitHub** (`gh variable set BROWSER_TESTS -b on`). Paused by the user on 2026-12-27 because they took over 20
  minutes. First look at three that failed once on GitHub's slow computer:
  the start of `story-2-8-change-a-bottle`, `story-2-7-regression-tomorrow` and the last test of `story-2-1-bourbon-page-order`.
- [ ] Until email is set up on staging, a password reset writes its working link to staging's private log. Set up email before real people use staging.

## Phase 7
- [x] (Phase 10, story 8.8) **List the requests someone sent on Friends,** with Take back. Now they have to search for the person again. One that was declined must look the same as one that waits. (UX-6, a small extra)
- [x] (Phase 10, story 8.13) Links in the news are 20px high instead of 44px. The accessibility standard allows that inside a sentence. (UX-4)
- [ ] When removing a bottle or tasting fails without a connection, the keyboard loses its place in the question. Remove and Block of friends have the fix: `aria-disabled` in `ChangeButton`. (UX-9)
- [ ] On Back, a former friend's page can show for a moment, until the server answers. Without a connection it stays.
- [ ] A new page with something of a friend's has to be added to `showsFriends` in `resources/js/lib/refresh-on-back.ts`, or Back shows it as it was. (STD-13)
- [ ] On a slow connection, what someone types in the friend search right after tapping Add is lost. (QA-5)
- [ ] If a switch was changed on another device while the settings form was open, and the username is then refused, the form starts afresh without saying why. Nothing wrong is saved. (BUG-6)
- [ ] `StashBrowser` is about 90 lines, over the size guide of about 60. (STD-12)

## Phase 6
- [ ] The names of the half-star buttons (rating form) and of some stash slots leave out the text they show, which can trip voice control. Fix them, then take `label-content-name-mismatch` out of `disableRules` in `e2e/support.ts`.
- [ ] A whiskey name in a right-to-left script scrambles the price and stars in the best-buy sentence. `<bdi>` around names should fix it. (QA-4)
- [ ] `summary-tiles.tsx` repeats the markup of `Card` in `chart-card.tsx`. (STD-3)
- [ ] `RankedBars` has an `accent` option nobody uses. (STD-4)
- [ ] The proof ranges are typed twice in `src/analytics/proof.rs`, and the minimums of the charts have three different names. (STD-5)
- [ ] Rarity mix shows the pips below the word, and its table only the word. Elsewhere they're beside it. (stats update, UX-5)
- [ ] Someone with 3 or more bottles, all without a rarity or style, still reads "Add 3 bottles". The note says why. (stats update, BUG-1)
- [ ] The order of the rarities is in `src/analytics/rarities.rs` and in `resources/js/components/rarity.tsx`. (stats update, STD-5)
- [ ] `on_shelf` counts bottles in `buy_again.rs` and whiskeys in `not_tried.rs`. (stats update, STD-7)
- [ ] The names of the tests in `e2e/analytics-page.spec.ts` don't follow the `story_<id>_<slug>` pattern. (stats update, STD-9)
- [ ] `phase-6-plan.md`, `phases/phase-6.md` and `docs/design/prototype.html` still describe the two removed stats, as history. (stats update, STD-1 to 3)
- [ ] Build the Docker image once before the next deploy: the `Dockerfile` has a new line for the demo shelf, tried only outside Docker.

## Story 7.13 (store prices)
- [ ] The day of a price an admin sets is the server's (UTC), so in the evening in the US it's tomorrow's. (BUG-3)
- [ ] `amount_as_typed` is in `src/stash/new_bottles.rs`, and the admin's catalog page uses it too. Move it somewhere shared. (STD-3)
- [ ] The page of a bottle doesn't show the store price that an own value would replace. (UX-4)

## Phase 10 (the friends redesign)
- [ ] `StashBrowser` is 135 lines and holds the layout of one's own stash and a friend's. This replaces STD-12 of Phase 7. (STD-1)
- [ ] `tests/friend_stash.rs` and `tests/friends_feed.rs` are far over 400 lines, and the test files copy each other's setup for friends and shelves. (STD-2, STD-3)
- [ ] The rule for "bought in" is in `src/friends/stats.rs` and in `src/analytics/distilleries.rs`. (STD-4)
- [ ] "Keeps their stash private" and stars with their number are written out on each page of a friend. (STD-6, STD-7)
- [ ] On "What friends see", saving a new username or unblocking someone drops a switch that was changed and not saved, without asking. So does opening the preview for someone without a username, with what they typed. (UX-7)
- [ ] Whoever asked someone and later finds that person's new username in search sees that they asked them before. It was like this before Phase 10, and it doesn't tell what the answer was. (SEC-4, QA-7) The user decides: does search treat a new name as not asked yet?
- [ ] After a tap on "Add to your wishlist" on the page of someone who isn't a friend anymore, nothing says that the whiskey was saved. (BUG-2, QA-6)
- [ ] The last step of "a card shows the newest bottles" in `e2e/story-8-7-friends-page.spec.ts` fails about one time in three on a slow computer, also before the small improvements: Enter right after Back is lost while the page is asked for again.
- [ ] Someone who came from "Add to wishlist" and opens a whiskey's page, or sends a missing one, is offered "Add bottle" first. "Add to wishlist" is beside it. (small improvements, UX-2)
- [ ] Lighthouse isn't installed, although `harness.md` lists it. Install it, or take it out of the checks of the UX reviewer.

## Story 2.11 (sorting and filtering the catalog)
- [ ] After a filter and then a search, Back goes to the list from before the filter: a search takes the place of the step before it, as in the stash. (QA-3)
- [ ] With the arrow keys in a closed menu, each option passed is a step for Back in Chrome, as in the stash. (UX-3)
- [ ] After a search that finds nothing, "Show all whiskeys" leaves the keyboard at the top of the page. (UX-2)
- [ ] `lib/catalog.ts` has a second `useWanted`, simpler than the one in `lib/stash-wanted.ts`, and its own `countFilters`. (STD-4)

## For later phases
Deleting an account happens in one place: `src/actions/accounts.rs`. Anything new that belongs to a person is deleted there.
- [ ] **Not urgent: let an admin take an approved bourbon out of the catalog.** Asked for by the user on 2026-12-26. Decide first what people who have it on their shelf see (Phase 4 adds shelves). Hiding it, so it can come back, is safer than deleting. Rule 4 in `../product/catalog.md` changes with it.
- [ ] **When photos arrive: merging leaves the merged entry's image behind.** Decide whether the kept one takes it when it has none.
- [ ] An admin merging two bourbons at the very moment someone downloads their data can split one bourbon over two lines of the file. Nothing is lost, and downloading again fixes it. (Phase 5, BUG-5)
- [ ] Someone who presses Back in the split second after choosing a photo, and then stays, may have to press Back twice later. The server's answer arrives while Back is being undone, so Inertia adds a step. Nothing is lost. (Phase 5, QA-1)
