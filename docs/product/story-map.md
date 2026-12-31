# Story map

**Rules for every story** (from the 2026-12-12 review):
- Any story that touches a user's own data includes an **ownership test**: another user gets 404.
- Test names carry the story number, e.g. `story_2_7_open_a_sealed_bottle`.

Seven jobs users hire the app for (numbers 4 and 5 are reserved for the parked map and visits, see `optional-features.md` → Parked). Under each: the stories, split at the **MVP line**. Every MVP story has acceptance criteria (AC); a feature with no story here is out of scope.

---

## Job 0: Get in (foundation)
*I want an account so my data is mine and follows me between phone and computer.*

**MVP**
- **0.1 Sign up / log in** with email+password or Google.
  - AC: new user can create an account and land on an empty shelf in under 1 minute.
  - AC: logging in on a second device shows the same shelf.
  - AC: passwords need at least 12 characters, no composition rules, and are rejected if found in breached-password lists.
  - AC: a failed login shows the same message whether the email exists or not; repeated failures are rate-limited.
- **0.2 Age gate**: confirm date of birth at signup.
  - AC: users under 21 cannot create an account.
  - AC: a first-time Google sign-in asks for date of birth before reaching the app (Google doesn't provide it).
- **0.3 Delete account**.
  - AC: deleting removes the user's shelf, bottles, tastings and photos (including the files in R2); the user is told this cannot be undone.
  - AC: approved bourbons the user submitted stay in the catalog with the submitter removed.
- **0.4 Reset password** by email (sent through Resend).
  - AC: the reset link works once and expires within 1 hour.
  - AC: the "check your email" response is the same whether or not the email has an account.
- **0.5 Light or dark** (the user, 2026-12-31)
  - AC: the profile page has Same as device, Light and Dark. A tap changes the page at once, with nothing to save.
  - AC: the choice wins over the device's setting on every page, logged out too, and is still there on the next visit. The other colors never flash first.
  - AC: it's kept on this device only. Until someone chooses, the device decides, as before.

---

## Job 1: Check in the store
*When I'm in a store, I want to quickly check what I already own or rated, so I don't double-buy or buy something I disliked.*

**MVP**
- **1.1 Search my shelf** by name, brand or distillery, across all three states.
  - AC: on a phone, typing 3 letters shows matches in under 1 second, each with its state (Owned/Tasted/Wishlist), my rating, and for Owned how many bottles are sealed and open.
- **1.2 Filter my shelf** by state, bottle status, style, distillery, rating.
  - AC: filters combine (e.g. Owned + wheated + 4★ and up; or Open bottles only).
  - AC: searching "killed" matches Finished.
- **1.3 Sort my shelf**: Recently added (default), Name A–Z, My rating, Rarity, Proof, Open first.
  - AC: Given my stash, when I choose a sort, then the grid and the list both use it, and it combines with any filter.
  - AC: ties sort by name; bourbons I haven't rated go last for My rating, never first.
  - AC: Recently added goes by when I put the bourbon on my shelf or added its newest bottle, whichever is later. The purchase date doesn't matter, and moving, opening or finishing a bottle isn't adding (provisional, `decisions.md` K).
  - AC: my choice is remembered on this device and in my profile, so it's the same next time and on another device.
  - AC: search results keep relevance order (exact and starts-with matches first), not the chosen sort, so the store lookup isn't slowed (`design.md` principle 1).

**Later** (see optional features): offline lookup.

---

## Job 2: Add a bottle fast
*When I get a new bottle, I want to add it in seconds, so the shelf stays accurate.*

**MVP**
- **2.1 Search the catalog and add** as Owned / Tasted / Wishlist.
  - AC: a known bourbon can be found and added as Owned in 3 taps after search.
  - AC: each result shows the stock image, proof and age.
  - AC: "Add bottle" and "Add to wishlist" on the stash open the catalog with what to do there ("Find your whiskey first, then tap Add."), and that choice is made already in the form.
- **2.2 Pick a release** (batch, year, store/barrel pick) when the product has them; optional.
  - AC: adding without choosing a release works.
- **2.3 Owned details**: price, store, purchase date (all optional), and "How many?" (default 1).
  - AC: adding 3 creates 3 bottles, each Sealed, sharing price, store and date; each can then change status on its own.
  - AC: bottle size defaults to 750 ml and can be set to 375, 700, 1000 or 1750 ml without adding a step to the 3-tap add.
- **2.4 Move between states** (e.g. Wishlist → Owned).
  - AC: moving keeps existing ratings.
- **2.5 Add a missing bourbon**: name, brand, distillery, proof, age, optional photo.
  - AC: it appears on my shelf immediately, marked "pending review" in the catalog; other users don't see it until approved (they get 404 on its page and it never shows in their search).
  - AC: right after sending it, the page asks whether I have a bottle of it, and takes me to the form to add one.
- **2.6 Optional personal photo** of my bottle.
  - AC: shows on my shelf only; others still see the stock image.
  - AC: location data (EXIF/GPS) is stripped before upload, and the stored file has none.
- **2.7 Bottle status**: mark each bottle Sealed, Open or Finished, with dates (rules and diagram in `decisions.md` I).
  - AC: Given a Sealed bottle, when I mark it Open, then its status is Open and `opened_on` is today unless I pick an earlier date.
  - AC: Given an Open bottle, when I mark it Finished, then `finished_on` is set and must be on or after `opened_on`.
  - AC: Given a Sealed bottle, when I mark it Finished (gift, given away), then it is Finished with no `opened_on`.
  - AC: a future date, or `finished_on` before `opened_on`, or `opened_on` before the purchase date, is rejected with a message on the field.
  - AC: Undo moves back one step and clears that step's date.
  - AC: Given my only remaining unfinished bottle of a bourbon, when I finish it, then the shelf entry becomes Tasted, my stash lists it under Finished (2.12), I see a notice with Undo, and the bottle stays in the bourbon page's history. Adding a new bottle makes it Owned again.
  - AC: the shelf shows per bourbon "2 sealed · 1 open"; status is changed in one tap from the shelf on a phone (44px targets).
  - AC (ownership): another user changing or viewing my bottle gets 404.
- **2.8 Fix a mistake** (`decisions.md` K).
  - AC: I can change a bottle's release, price, store, size and dates; the same date rules apply.
  - AC: removing a bottle asks first; the bourbon then goes back to how it was before that bottle, or to Tasted if a finished bottle is left. A rated bourbon that was on the wishlist goes back to the wishlist.
  - AC: I can take a bourbon off my wishlist or shelf; one with bottles or tastings says to remove those first, except that leaving the wishlist makes it Tasted.
  - AC (ownership): another user's bottle or entry gives 404.

- **2.9 Blanton's letters**: the letter on each stopper, and the set of eight that spells the name (`decisions.md` N).
  - AC: adding or changing a Blanton's bottle offers B, L, A, N, T, O, N: and S, or "Not sure yet". It's optional, says which I have, and whether a new one completes the set or is a spare. No other whiskey has it. Several bottles added at once get theirs one by one.
  - AC: the details of every Blanton's show the same set, with missing letters outlined. Tapping one says which whiskey it came from. All eight stand on a barrel stave.
  - AC: with a letter found, each Blanton's has a 5/8 tag in the grid, "Stoppers: 5 of 8" in the list, and "Stoppers: need A, second N and S" in search until the set is complete.
  - AC: finishing a bottle keeps its letter, and removing the bottle takes it away. The export has it.
  - AC: in a friend's stash, only the letters of sealed and open bottles count.

- **2.10 A bottle that looks like the real one**: each whiskey's drawing has its own shape, stopper, label and colors (`design.md`, "The drawn bottle").
  - AC: every whiskey in the catalog's drafts has a look, the same in the grid, the lists, the search and its own page. Bottles that differ within a brand differ here too.
  - AC: a brand nobody has drawn, such as one I just added, keeps the plain bottle in its style's color.
  - AC: the name is in our own lettering, with no logo or label art, and the page says it's our drawing.

- **2.11 Sort and filter the catalog**: find a kind of whiskey without knowing its name (`decisions.md` O).
  - AC: I can filter by type, style, rarity, price range, proof and whether it's in my stash (owned, tasted or on my wishlist). Filters combine with each other and with a search, and each choice counts at once.
  - AC: I can sort by name (default), rarity (Legendary first), proof (highest first), age (oldest first) and price range (lowest first). Ties go by name, and what isn't known goes last.
  - AC: a new search starts with the best match. I can then choose another order for it.
  - AC: the page says how many are left and which filters are on, with one tap to clear them. With nothing left, that comes before adding a missing whiskey.
  - AC: it's all in the address, so Back, reload and bookmarks keep it. A choice goes back to page 1, and turning the page keeps the choices.
  - AC: no filter or order shows a whiskey that isn't approved to anyone but its sender.

- **2.12 Finished bottles have their own tab** (`decisions.md` I).
  - AC: my stash has the tabs Owned, Finished, Tasted and Wishlist, each with how many whiskeys it lists. On a phone the numbers are below the names, and all four fit at 320px.
  - AC: Finished lists every whiskey I finished a bottle of, also when I still have another or want one again. Tasted lists only those without a finished bottle.
  - AC: each is drawn as empty glass and says when: "Finished May 2026", "2 finished, last in May 2026", and "1 sealed left" if there's more.
  - AC: "Recently added" is "Recently finished" there: the last one finished comes first.
  - AC: from there I can add a bottle in one tap, or put it on my wishlist.
  - AC: finishing the last bottle says "It's under Finished now", with Undo.
  - AC (privacy): friends have no such tab, number or date, whatever address they type. To them it's Tasted.

**Later**: barcode scan, CSV import. A stopper without its bottle.

---

## Job 3: Record a tasting
*When I taste something, I want to record what I thought, so I remember and the app learns my taste.*

**MVP**
- **3.1 Rate**: 1–5 stars, half steps.
  - AC: rating a bourbon not on my shelf adds it as Tasted.
- **3.2 Review**: optional nose / palate / finish notes and flavor tags from the fixed list.
  - AC: a rating can be saved with stars only.
- **3.3 Multiple tastings** of the same bourbon over time, with dates.
  - AC: the bourbon page shows my tasting history; the shelf shows my **latest** rating; the bourbon page also shows my average.
- **3.4 Fix a tasting**: change or remove it (`decisions.md` K).
  - AC: removing asks first; the shelf and the average then use the tastings that are left.
  - AC (ownership): another user's tasting gives 404.

**Later**: blind tasting / flight mode.

---

## Jobs 4 and 5: parked
The distillery map (stories 4.1–4.4) and visit checklist (5.1–5.3) are parked as of 2026-12-22. Full stories and design: `optional-features.md` → Parked. Not in the MVP.

---

## Job 6: Find something new
*When I'm looking for something new, I want suggestions based on what I liked, with reasons, so I trust them.*

**MVP (data capture only)**
- **6.1 Export my data** as JSON (ratings, reviews, tags, shelf, wishlist, bottles with status and dates) and CSV.
  - AC: the JSON follows a documented shape (to be written with the tech plan) the future AI tool will use.
- **6.2 "Recommendations: coming soon"** placeholder in navigation.

**Later**: AI recommendation assistant (decisions.md E).

---

## Job 7: Know my collection
*When I look at my collection, I want to see what I paid, what I drink and what I love, so I buy smarter and enjoy what I have.*

One page, **Analytics**, built only from data the app already has (rules in `decisions.md` J). The parts are in this order: 7.1 with 7.13, 7.8, 7.9, 7.10, 7.7, 7.12, 7.11, 7.3, 7.4, 7.6. Every chart is computed on the server from the current user's rows only, has a one-line text summary and a "Show as table" view, a hover tooltip per mark, and a minimum amount of data below which it shows the empty-state line instead. Single-series charts use one hue; "emphasis" means one accent mark with the rest in gray, also named in text. No pie, donut, radar or dual-axis charts. All dates use a frozen clock in tests.

**Applies to every story in this job:**
- AC: Given the fixed analytics fixture shelf (`tests/fixtures/analytics_shelf`), every figure, bar and point matches the expected values worked out by hand in `docs/tech/analytics-expected.md` **before** the code is written. Any difference fails.
- AC: a bottle with no price is never counted as $0; it appears in the "not counted: N" note.
- AC: no text on the page contains "worth", "market" or "resale", or "value" other than "own value".
- AC (ownership): user B's analytics never include user A's bottles or tastings, and the page has no route that takes a user id.
- AC: each chart's table view shows the same numbers as the chart; charts pass axe (WCAG 2.2 AA: 1.1.1 text alternative, 1.4.1 not color alone, 1.4.11 3:1 contrast for marks) in light and dark mode.

**MVP**
- **7.1 Collection summary tiles**: Paid for what's on my shelf; bottles Sealed / Open / Finished; average cost per pour of my Open bottles.
  - Question: *what's on my shelf, and what did it cost?*
  - Query: `count(*) filter (where status = …)`, `sum(price) filter (where status in ('sealed','open'))`, `avg(price / (size_ml / 44.36)) filter (where status = 'open' and price is not null)` from `bottles where user_id = $me`.
  - Form: KPI row of stat tiles (not a chart).
  - AC: Given 2 Sealed bottles at $40 and $60, 1 Open at $30 and 1 Sealed with no price, when I open Analytics, then "Paid for what's in your stash" shows $130 and "not counted: 1 bottle".
  - AC: Given an Open 750 ml bottle at $50, then cost per pour shows $2.96.
  - Minimum: 1 bottle. Empty state: "Add a bottle to see your collection summary."
- **7.2 Spending by month**: removed by the user on 2026-12-30.
- **7.3 Rating vs price paid**: one dot per bourbon I've both bought and rated.
  - Question: *do I actually like the expensive ones more?*
  - Query: average `price` per product from my bottles (with a price), joined to average `stars` per product from my tastings.
  - Form: scatter, x = price paid ($), y = my average stars (0.5–5); every dot the base hue except the **best buy** (highest stars; ties go to the lower price; only bourbons at or below my median price), in the accent hue with a direct label. Hover targets use nearest-point, at least 24px.
  - AC: Given 5 bourbons priced and rated, then 5 dots appear and the best buy is labelled with its name, price and stars.
  - AC: a bourbon I rated but never priced is not plotted and is counted in the note.
  - Minimum: 5 bourbons with both a price and a rating. Empty state: "Rate and price 5 bourbons to see whether price matches your taste."
- **7.4 What I love tastes like**: flavor tags on my 4★-and-up tastings.
  - Question: *what flavors do the bourbons I love have in common?*
  - Query: for tastings with `stars >= 4.0`, the share carrying each flavor tag (`count(distinct tasting_id) / count of loved tastings`), top 8.
  - Form: ranked horizontal bars, largest first, one hue, % at the bar end. Not a radar chart: bar length is read more accurately than radar area, and tag order has no meaning.
  - AC: Given 4 tastings at 4★+, 3 tagged "caramel" and 1 tagged "cherry", then caramel shows 75% and cherry 25%.
  - AC: untagged loved tastings stay in the denominator and the note says "N of M top-rated tastings have tags".
  - Minimum: 3 tastings at 4★+ with at least one tag. Empty state: "Rate 3 bourbons 4 stars or more and add flavor tags to see what you love."
- **7.5 How long an open bottle lasts**: removed by the user on 2026-12-30.
- **7.6 Proof spread**: proof of the bottles on my shelf (Sealed or Open), using the release's proof when it overrides the product's.
  - Question: *how hot do I drink, and which range do I rate best?*
  - Query: bottles grouped into bins under 90, 90–99, 100–109, 110–119, 120–129, 130+ proof; separately, my average stars per bin from tastings.
  - Form: column chart of bottle counts per bin, one hue. The bin with my highest average rating (at least 2 tastings in it) is the accent, with a direct label such as "Your best-rated range: 100–109 proof (4.3★)". The rating is text, not a second axis.
  - AC: Given 6 shelf bottles at 90, 100, 100, 107, 115 and 125 proof, then the bins read 0 / 1 / 3 / 1 / 1 / 0.
  - Minimum: 5 bottles on the shelf. Empty state: "Add 5 bottles to see your proof spread."
- **7.7 Style mix**: bottles on my shelf by style.
  - Question: *what kinds of bourbon fill my shelf?*
  - Query: count of Sealed and Open bottles per catalog style; a bottle with several styles counts once in each.
  - Form: ranked horizontal bars, largest first, one hue. A note explains that the totals add up to more than the bottle count.
  - AC: Given 3 bottles, styles {wheated, bottled-in-bond}, {wheated} and {high-rye}, then wheated 2, bottled-in-bond 1, high-rye 1.
  - Minimum: 3 bottles on the shelf. Empty state: "Add 3 bottles to see your style mix."

**Added on 2026-12-30**, asked for by the user. "On the shelf" is Sealed or Open. A whiskey's stars are the average of all my ratings of it.
- **7.8 Buy again**: whiskeys I love and am running low on.
  - Question: *which favorites should I look for in the store?*
  - Query: whiskeys with an average of 4.0 stars or more and 0 or 1 bottles on the shelf, with the newest purchase that has a price.
  - Form: list of links, not a chart. The most stars first, then fewer bottles, then name. At most 10, and it says when there are more. Each shows its stars, "1 left", "None left" or "Not in your stash" (never had a bottle), and what I last paid.
  - AC: Given a whiskey rated 4 and 5 with one Sealed bottle, then it shows "1 left"; when I add another bottle, then it's gone from the list.
  - AC: an average that only rounds to 4.0 isn't enough.
  - AC: a bottle without a price never counts as the last one paid.
  - Empty state: "Whiskeys you rate 4 stars or more show up here when you're running low."
- **7.9 Not tried yet**: whiskeys on my shelf that I haven't rated.
  - Question: *what do I own and not know yet?*
  - Query: whiskeys with a Sealed or Open bottle and no tasting of mine.
  - Form: list of links. Those with an open bottle first, marked "Open", then by name. At most 10, and it says when there are more.
  - AC: Given 3 whiskeys on the shelf and 1 of them rated, then the summary line reads "2 of your 3 whiskeys aren't rated yet."
  - Empty states: "You've rated every whiskey in your stash." and, with nothing on the shelf, "Add a bottle to see what you haven't tried."
- **7.10 Top distilleries**: bottles on my shelf by distillery.
  - Question: *whose whiskey do I keep buying, and do I like it?*
  - Query: count of bottles on the shelf per distillery, upper and lower case being the same; the average of all my ratings of its whiskeys.
  - Form: ranked horizontal bars, top 8, then by name, one hue. The stars are text, not a second axis; "not rated" without any. Distilleries starting with "sourced" are one group, "Bought in or undisclosed", always last and outside the 8.
  - AC: Given 2 bottles from "Far Mill", 1 from "FAR MILL" and 4 "sourced (MGP)", then Far Mill shows 3, above "Bought in or undisclosed" with 4.
  - Minimum: 3 bottles on the shelf. Empty state: "Add 3 bottles to see your top distilleries."
- **7.11 Rarity mix**: bottles on my shelf by rarity, using the release's when it has its own.
  - Question: *how special is my stash?*
  - Form: horizontal bars from Common to Legendary, zeros included, with the word and pips. One hue, never the rarity colors.
  - AC: a bottle of a whiskey without a rarity is counted in the note.
  - Minimum: 3 bottles on the shelf. Empty state: "Add 3 bottles to see your rarity mix."
- **7.12 Best-rated styles**: my average stars by style.
  - Question: *which styles do I like best?*
  - Query: per style, the average of its rated whiskeys' own averages; only styles with 2 or more rated whiskeys.
  - Form: ranked horizontal bars on a scale of 0 to 5 stars, one hue, each with "from 5 whiskeys". Highest first, then more whiskeys, then name.
  - AC: Given a wheated whiskey rated 5, 5 and 5 and another rated 2, then wheated shows 3.5: each whiskey counts once.
  - AC: a rated whiskey without a style is counted in the note.
  - Minimum: 2 such styles. Empty state: "Rate a few more whiskeys to see which styles you like best."
- **7.13 At store prices**: about what my shelf would cost in a store, beside what I paid.
  - Question: *what would it cost to buy all this again?*
  - Query: over my Sealed and Open bottles, `own_value`, or else `products.store_price * size_ml / 750` of an approved whiskey. Rules in `decisions.md` J.
  - Form: a tile in the summary (7.1), "About $1,240", with where the prices come from under the tiles.
  - AC: Given the fixture shelf, then it reads "About $640", "Not counted: 2 bottles without a store price." and "Includes your own value for 2 bottles.", and what I paid stays $360.
  - AC: a total under $100 is to the dollar, any other to $10. Halves go up, and only the sum is rounded.
  - AC: Given I enter my own value on a bottle's page, then it counts in place of the store price, whatever the bottle's size. It takes 0 to 999,999.99 or nothing, and stays when I open or finish the bottle.
  - AC (ownership): only I see my own values and this total. Friends, strangers and admins never do.
  - AC: a whiskey I suggested has no store price until it's approved.
  - AC: an admin can change a whiskey's store price on its page. Loading a list never overwrites that.
  - Empty states: with nothing on the shelf, "Nothing in your stash now". With no price for any bottle, "None of your bottles has a store price yet. You can add your own value to a bottle."

**Later**: compare my flavor profile with my low-rated tastings.

---

## Job 8: Share with friends
*When my friends drink something good, I want to know, so I find bottles I'd like and have something to talk about.*

Friends only: nobody sees anything of mine until we both agreed (rules in `decisions.md` M). Built before Job 7, as Phase 7. Order, shared files and data: `../tech/phase-7-plan.md`.

**Applies to every story in this job:**
- AC (ownership): the profile and stash of someone who isn't my friend give the same 404 as a person who doesn't exist. That includes someone I asked, someone who asked me, a former friend and anyone blocked.
- AC: no page, and nothing in the data sent with it, holds a friend's price, store, purchase, opening or finishing date, finished bottles, photo, email, date of birth, or a whiskey that isn't approved.
- AC: turning one of my switches off, being removed or being blocked takes effect at the friend's next request.

**MVP**
- **8.1 Pick a username and what friends see**
  - AC: Given I have no username, when I open Friends, then I'm asked to pick one, with the three switches below it: stash (on), wishlist (on), written notes (off). Nobody can find me or ask me before that, and the rest of the app works as before.
  - AC: a username has 3 to 20 letters, numbers or underscores. "SamR" and "samr" are the same one, and a taken or reserved one is refused with a message on the field.
  - AC: I can change or remove my username and set the switches on my profile page. Friends stay friends. The old name stops working in search and links, and someone else can take it.
  - AC: saving goes back to the page I was on, so someone who came by a share link continues there.
  - AC: the privacy page, the terms and the "Left out" line under Download your data say what friends can see and what is kept.
- **8.2 Add a friend**
  - AC: Given I know someone's username, when I type its first 3 letters, then I see at most 10 matches and can ask one in 1 tap. Each shows only the username and Add, Requested, Accept or Friends.
  - AC: the other person sees my name and username under Friends, with Accept and Decline. Accepting makes us friends on both sides. If we both asked, we're friends at once.
  - AC: declining isn't announced: I still see Requested. I can take it back and ask again, but the other person isn't shown it again. They can still ask me.
  - AC: Share gives a link with my username that works for any number of people. Someone who isn't logged in logs in or signs up, with a password or Google, and lands on that username with Add.
  - AC: a link to an unknown username, to someone who blocked me or to someone I blocked says "Nobody here has that username."
  - AC: 20 requests a day per person; the next one says when I can ask again.
- **8.3 See, remove and block friends**
  - AC: Friends is a place in the navigation, between Catalog and For you. It has the feed, waiting requests, my friends, search and Share.
  - AC: it has a dot, also read out by a screen reader, when a request waits or there is feed news since I last opened it.
  - AC: removing a friend asks first and ends access on both sides. They aren't told. Either of us can ask again.
  - AC: blocking also ends the friendship and any request. A request of theirs counts as declined, so to them it looks unanswered, and I never see it again, also not after unblocking. The blocked person can't find me or ask me. I can unblock them from a list, which doesn't make us friends again.
  - AC: deleting an account deletes its friendships, requests, blocks and username.
- **8.4 Look at a friend's profile and stash**
  - AC: the page shows their name and username, how many whiskeys they own and have tasted, and up to 5 flavors they use most on tastings of 4 stars and up.
  - AC: their stash has the tabs, list, grid, search, filters and sort of mine, and nothing that changes it. My own sort applies, and "My rating" reads "Their rating".
  - AC: each whiskey shows their latest stars and whether I own it, tasted it or want it.
  - AC: In common keeps only whiskeys we have both owned or tasted, with both latest ratings.
  - AC: a whiskey with only finished bottles is just Tasted. There's no Finished filter, and "killed" and "finished" are ordinary search words.
  - AC: with the stash or wishlist switched off, its tabs and counts are gone, and the page says that they keep it private.
- **8.5 Friends feed**
  - AC: Friends shows what friends did in the last 90 days, newest first: rated a whiskey, added bottles, added to the wishlist. My own things aren't in it.
  - AC: everything one friend adds on one day (where I am, by my browser's time zone) is one line: "Sam added 24 bottles", which opens to the whiskeys.
  - AC: a first bottle of something that was on their wishlist reads "Sam found Blanton's", only while their wishlist is shared.
  - AC: news is placed by when it was entered. A tasting from another day also shows its own date.
  - AC: changing something changes its line where it stands. Removing or undoing it removes the line.
- **8.6 Friends on a whiskey's page**
  - AC: below my own bottles and tastings, I see which friends own, tasted or want this whiskey, with their latest stars, and their notes if they share those.
  - AC: without any, nothing extra shows. The page asks the database the same number of questions for 1 friend as for 30.

- **The friends redesign (2026-12-31, Phase 10).** Stories 8.7 to 8.13 replace the pages of 8.1 to 8.5. What friends may see stays the same. Where the two differ, these win. For all: phone (390px, nothing cut off at 320px) and computer, light and dark, keyboard and screen reader.
- **8.7 Friends page** (`/friends`)
  - AC: each friend is a card that opens their page: name, how many whiskeys they own, the 4 newest they own with my marks and "+N", and one hint: "2 you want", or else "3 new to you", or else nothing.
  - AC: at 390 by 844 with a request waiting and a full feed, the first friend's card is visible without scrolling.
  - AC: someone who shares only a wishlist says "Shares a wishlist only" and shows bottles from it. Someone who shares nothing is just a name.
  - AC: waiting requests are on top, with Accept and Decline, and Block in a menu. A few lines of news are below, with "See all". Without friends, the page says what it's for and how to start.
  - AC: the page asks the database the same number of questions for 1 friend as for 30.
- **8.8 Add a friend** (`/friends/find`)
  - AC: search and my share link have their own page.
  - AC: "Waiting for an answer" lists whom I asked, each with Take back. Someone who declined or blocked me is in the list like anyone who hasn't answered: same words, same place, same data. The list keeps the username they had when I asked, so a new one stays unknown to me.
- **8.9 What friends see** (`/friends/sharing`, `/friends/preview`)
  - AC: the switches, my username, whom I blocked and what is never shown are on one page. The profile page links to it. The stash switch says that it's also about the Stats tab.
  - AC: without a username, Friends still asks for one first, and a share link still works as in 8.1 and 8.2.
  - AC: the preview shows my own page as a friend sees it by the switches of now, says so on top, and changes nothing.
- **8.10 A friend's stash** (`/friends/{friend}`)
  - AC: the top is small: back, name, "@username · 14 owned · 4 tasted", a menu with Remove and Block that both ask first, and the tabs Stash, Stats and "You and Robin". The first bottle starts at most 440px from the top at 390px. (Until 2026-12-31: at most 30px lower than on my own stash, which starts higher since then.)
  - AC: a bottle on my wishlist has a bookmark and one I own a tick, also in words.
  - AC: "You want", "New to you" and "Both own" narrow the list. Each shows how many it leaves with the tab, search and other filters of now, and stays in the address. One that can't apply isn't there. They replace "In common".
  - AC: the details show their bottles, stars, flavors and, if shared, their note, then what I have of it, with "Add to your wishlist" when it isn't on my shelf. That stays on their page, in the same place. The list shows both ratings.
- **8.11 You and a friend** (`/friends/{friend}/together`)
  - AC: what they have and I want; what I have in a sealed or open bottle and they want; what we both rated, furthest apart first and then by name; and their favorites (latest rating 4 stars and up) that aren't on my shelf, each with a tap to my wishlist.
  - AC: a list that needs something they keep private isn't there, and one line says what they keep private. A long list says how many more there are. The friend is told nothing.
- **8.12 A friend's stats** (`/friends/{friend}/stats`)
  - AC: flavors, styles, rarity and distilleries, counting whiskeys they own or tasted. No prices, no numbers of bottles, no dates. Worked out by hand first in `../tech/friend-stats-expected.md`.
  - AC: with the stash private the tab is gone, and the address says that they keep it private.
- **8.13 News** (`/friends/news`)
  - AC: each line has the drawn bottle, the stars and my mark, and links of 44px.
  - AC: whiskeys one friend added on one day are one line that opens. Added, found and rated for the same whiskey, friend and day are one line.
  - AC: undoing or removing something takes it out of its line, and the last one takes the line away. "Found" still needs a shared wishlist. Opening Friends or its news clears the dot.

**Later**: a "Cheers" button, a public profile, "opened a bottle" in the feed (needs a stored time), hiding one whiskey, different switches per friend.

---

## Admin (you)
**MVP**
- **A.0 Create the first admin** with a console command: `user:promote-admin <email>`.
  - AC: there's no way to become admin through the web app; normal users get 403 on every admin route.
- **A.1 Approve catalog entries**: review AI-drafted and user-submitted bourbons; approve, edit, reject, or merge duplicates.
  - AC: merging moves every shelf entry, bottle and tasting to the kept product. A user who had both keeps the stronger state (Owned > Tasted > Wishlist) and loses no tastings or bottles.
  - AC: nothing appears in the shared catalog without approval.

(A.2, editing distilleries, is parked with the map.)
