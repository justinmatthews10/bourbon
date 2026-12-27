# Story map

**Rules for every story** (from the 2026-12-12 review):
- Any story that touches a user's own data includes an **ownership test**: another user gets 404.
- Test names carry the story number, e.g. `story_2_7_open_a_sealed_bottle`.

Six jobs users hire the app for (numbers 4 and 5 are reserved for the parked map and visits, see `optional-features.md` → Parked). Under each: the stories, split at the **MVP line**. Every MVP story has acceptance criteria (AC); a feature with no story here is out of scope.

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
- **2.2 Pick a release** (batch, year, store/barrel pick) when the product has them; optional.
  - AC: adding without choosing a release works.
- **2.3 Owned details**: price, store, purchase date (all optional), and "How many?" (default 1).
  - AC: adding 3 creates 3 bottles, each Sealed, sharing price, store and date; each can then change status on its own.
  - AC: bottle size defaults to 750 ml and can be set to 375, 700, 1000 or 1750 ml without adding a step to the 3-tap add.
- **2.4 Move between states** (e.g. Wishlist → Owned).
  - AC: moving keeps existing ratings.
- **2.5 Add a missing bourbon**: name, brand, distillery, proof, age, optional photo.
  - AC: it appears on my shelf immediately, marked "pending review" in the catalog; other users don't see it until approved (they get 404 on its page and it never shows in their search).
- **2.6 Optional personal photo** of my bottle.
  - AC: shows on my shelf only; others still see the stock image.
  - AC: location data (EXIF/GPS) is stripped before upload, and the stored file has none.
- **2.7 Bottle status**: mark each bottle Sealed, Open or Finished, with dates (rules and diagram in `decisions.md` I).
  - AC: Given a Sealed bottle, when I mark it Open, then its status is Open and `opened_on` is today unless I pick an earlier date.
  - AC: Given an Open bottle, when I mark it Finished, then `finished_on` is set and must be on or after `opened_on`.
  - AC: Given a Sealed bottle, when I mark it Finished (gift, given away), then it is Finished with no `opened_on`.
  - AC: a future date, or `finished_on` before `opened_on`, or `opened_on` before the purchase date, is rejected with a message on the field.
  - AC: Undo moves back one step and clears that step's date.
  - AC: Given my only remaining unfinished bottle of a bourbon, when I finish it, then the shelf entry becomes Tasted, I see a notice with Undo, and the bottle stays in the bourbon page's history. Adding a new bottle makes it Owned again.
  - AC: the shelf shows per bourbon "2 sealed · 1 open"; status is changed in one tap from the shelf on a phone (44px targets).
  - AC (ownership): another user changing or viewing my bottle gets 404.
- **2.8 Fix a mistake** (`decisions.md` K).
  - AC: I can change a bottle's release, price, store, size and dates; the same date rules apply.
  - AC: removing a bottle asks first; the bourbon then goes back to how it was before that bottle, or to Tasted if a finished bottle is left. A rated bourbon that was on the wishlist goes back to the wishlist.
  - AC: I can take a bourbon off my wishlist or shelf; one with bottles or tastings says to remove those first, except that leaving the wishlist makes it Tasted.
  - AC (ownership): another user's bottle or entry gives 404.

**Later**: barcode scan, CSV import.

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
*When I look at my collection, I want to see what I've spent, what I drink and what I love, so I buy smarter and enjoy what I have.*

One page, **Analytics**, built only from data the app already has (rules in `decisions.md` J). Every chart is computed on the server from the current user's rows only, has a one-line text summary and a "Show as table" view, a hover tooltip per mark, and a minimum amount of data below which it shows the empty-state line instead. Single-series charts use one hue; "emphasis" means one accent mark with the rest in gray, also named in text. No pie, donut, radar or dual-axis charts. All dates use a frozen clock in tests.

**Applies to every story in this job:**
- AC: Given the fixed analytics fixture shelf (`tests/fixtures/analytics_shelf`), every figure, bar and point matches the expected values worked out by hand in `docs/tech/analytics-expected.md` **before** the code is written. Any difference fails.
- AC: a bottle with no price (or no purchase date, for spending) is never counted as $0; it appears in the "not counted: N" note.
- AC: no text on the page contains "worth", "market" or "resale".
- AC (ownership): user B's analytics never include user A's bottles or tastings, and the page has no route that takes a user id.
- AC: each chart's table view shows the same numbers as the chart; charts pass axe (WCAG 2.2 AA: 1.1.1 text alternative, 1.4.1 not color alone, 1.4.11 3:1 contrast for marks) in light and dark mode.

**MVP**
- **7.1 Collection summary tiles**: Paid for what's on my shelf; bottles Sealed / Open / Finished; average cost per pour of my Open bottles.
  - Question: *what's on my shelf, and what did it cost?*
  - Query: `count(*) filter (where status = …)`, `sum(price) filter (where status in ('sealed','open'))`, `avg(price / (size_ml / 44.36)) filter (where status = 'open' and price is not null)` from `bottles where user_id = $me`.
  - Form: KPI row of stat tiles (not a chart).
  - AC: Given 2 Sealed bottles at $40 and $60, 1 Open at $30 and 1 Sealed with no price, when I open Analytics, then "Paid for what's on your shelf" shows $130 and "not counted: 1 bottle".
  - AC: Given an Open 750 ml bottle at $50, then cost per pour shows $2.96.
  - Minimum: 1 bottle. Empty state: "Add a bottle to see your collection summary."
- **7.2 Spending by month**: the last 12 months.
  - Question: *when do I spend, and how much?*
  - Query: `date_trunc('month', purchase_date)`, `sum(price)`, `count(*)` over bottles with a price and a purchase date in the last 12 months, joined to `generate_series` so months with no purchases show $0 (a real zero, not missing data).
  - Form: column chart, one hue, months in order; direct label on the highest month only.
  - AC: Given bottles bought in March ($45) and November ($60 + $90), then March shows $45, November $150, the other 10 months $0, and the summary line reads "You spent the most in November ($150)."
  - AC: Finished bottles still count toward spending.
  - Minimum: priced, dated bottles in 2 different months. Empty state: "Add prices and purchase dates to see your spending over time."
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
- **7.5 How long an open bottle lasts**
  - Question: *how long does a bottle last me once I open it?*
  - Query: `finished_on - opened_on` for my Finished bottles that have both dates; `percentile_cont(0.5)` for the median; bins in days: under 30, 30–89, 90–179, 180–364, 365+ (labelled under 1 month, 1–3, 3–6, 6–12, 12+ months).
  - Form: headline stat (median days) above a column chart of the bins in their natural order, one hue. Below it, one text line: the bottle that's been open the longest right now.
  - AC: Given finished bottles open for 20, 45 and 200 days, then the median shows 45 days and the bins read 1 / 1 / 0 / 1 / 0.
  - AC: bottles finished without being opened (gifts) are left out and counted in the note.
  - Minimum: 3 finished bottles with both dates. Empty state: "Finish 3 bottles to see how long yours last."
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

**Later**: distillery breakdown, year-over-year spending, compare my flavor profile with my low-rated tastings.

---

## Admin (you)
**MVP**
- **A.0 Create the first admin** with a console command: `user:promote-admin <email>`.
  - AC: there's no way to become admin through the web app; normal users get 403 on every admin route.
- **A.1 Approve catalog entries**: review AI-drafted and user-submitted bourbons; approve, edit, reject, or merge duplicates.
  - AC: merging moves every shelf entry, bottle and tasting to the kept product. A user who had both keeps the stronger state (Owned > Tasted > Wishlist) and loses no tastings or bottles.
  - AC: nothing appears in the shared catalog without approval.

(A.2, editing distilleries, is parked with the map.)
