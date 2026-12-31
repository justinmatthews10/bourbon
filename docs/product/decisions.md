# Product decisions

Each record: the decision, why, and what it rules out. Date: 2026-12-12.

## A. Bourbon catalog is our own database
**Decision:** One shared catalog of bourbons that every user's shelf and ratings point to, stored in our own database. Details in `catalog.md`.
**Why:** No free, complete, maintained bourbon API exists (HB API is discontinued). Paid options (Whiskystats, Whiskybase) lean toward Scotch, cost money, and usually restrict storing their data and images. Owning the data also gives the future AI recommender rich local data.
**Consequences:** We maintain the data. To keep that manageable: seed ~300 popular bourbons, Claude drafts entries, an admin approves them, and users can add missing bourbons through the same approval flow. The catalog sits behind one internal interface so an outside API could add data later.

## B. Three shelf states
**Decision:** A user's link to a bourbon is **Owned**, **Tasted**, or **Wishlist**. Ratings attach to tastings, so users can rate without owning.
**Rules out:** fill level, low-bottle alerts.
*Changed 2026-12-22:* the original record also ruled out opened/finished status and stored a `quantity` per owned bourbon. Both are replaced by **I** below.

## C. Rating format
**Decision:** Overall rating of 1–5 stars in half steps. Optional nose / palate / finish notes and flavor tags from a fixed list (~30 tags in families: sweet, fruit, spice, wood, grain, other).
**Why:** Stars are fast. Tags make taste data structured enough for the future AI recommender to explain itself.
**Check:** The most common descriptors in the r/bourbon review archive should all map to a tag.

## D. Distillery map and visit checklist: parked (2026-12-22)
**Decision:** Not in the MVP. The full design (stories, data sources, map tech) is kept in `optional-features.md` → Parked, so it can come back unchanged.
**Why:** To ship the core shelf + tasting app sooner and put bottle status (I) in its place.
**Consequence:** a product's distillery is a plain text field in the catalog for now, not a link to a distillery record.

## E. Recommendations: AI assistant, designed now, built later
**Decision:** Recommendations will come from an AI tool (an LLM such as Claude) given the user's own ratings, reviews, flavor tags, shelf and wishlist, suggesting catalog bourbons with reasons. Not in the MVP.
**What the MVP does to prepare:**
- Captures ratings in structured form (stars + tags + text).
- Provides an "export my taste data" JSON; the AI tool will read the same shape.
- Ensures recommendations can only point to catalog entries.
- Shows a "Recommendations: coming soon" placeholder.

## F. Trust and legal
- 21+ age gate at signup.
- No selling, price brokering, or trading of bottles. A store price is an estimate of what a bottle costs new, not an offer (J).
- Shelves, bottles and tastings are private by default. Friends a person agreed to can see part of them (M).
- Users can export and delete all their data.
- Every catalog image has a recorded source and license (see `catalog.md`).

## H. Settled in the 2026-12-12 review
- **Shelf rating:** the shelf shows the latest rating; the bourbon page also shows the average.
- **Merging duplicates:** move all shelf entries, bottles and tastings to the kept product. A user who had both keeps the stronger state (Owned > Tasted > Wishlist).
- **Deleted accounts:** approved bourbons the user submitted stay in the catalog, with the submitter removed.
- **Pending submissions:** visible only to the person who submitted them until approved. If rejected, they stay visible to that person only (2026-12-26).
- **Deleted accounts with pending submissions:** the suggestion stays in the review queue without the person's name (2026-12-26).
- **Email:** password reset mail goes through Resend (free tier). Laravel Rust bundles Resend/SES transports, not SMTP.
- **Flavor tags:** the ~30 tags live in `data/seed/flavor-tags.csv`, checked against common r/bourbon descriptors.
- **Photos:** location data (EXIF/GPS) is stripped before upload.

## I. Bottle status: sealed / open / finished (2026-12-22, reverses part of B)
**Decision:** Each **physical bottle** is its own record with a status:

```
            open (sets opened_on)           finish (sets finished_on)
  Sealed ─────────────────────────► Open ─────────────────────────► Finished
     │                               ▲  ◄───────── undo ─────────────  │
     │                               └── undo (clears opened_on)       │
     └──────────── finish without opening (gift, given away) ──────────┘
                   (sets finished_on; opened_on stays empty)
```
- **Dates:** each move records a date, defaulting to today and editable. No future dates. `opened_on` ≥ purchase date, and `finished_on` ≥ `opened_on` (when those are set).
- **Undo:** moves back one step and clears that step's date. From Finished, undo returns to Open if `opened_on` is set, otherwise to Sealed.
- **Several of the same bourbon:** "How many?" when adding creates that many bottle records with the same price, store and date. Each then has its own status. `quantity` is gone.
- **Shelf state follows the bottles:** a bourbon is **Owned** while at least one bottle is Sealed or Open. When the last one is Finished, the shelf entry moves to **Tasted** automatically, with a notice and an Undo. Adding a new bottle moves it back to Owned. Finished bottles stay in the bourbon page's history.
- **Finished has its own tab** (story 2.12, approved by the user on 2026-12-31): Owned · Finished · Tasted · Wishlist. It lists every bourbon with a finished bottle, also one that's still Owned or on the wishlist, so a bourbon can be under two tabs. Tasted is then what someone tried without ever finishing a bottle of it. The shelf entry has no fourth state: the tab follows from the bottles (`listing::Tab`). Only the owner has this tab. To friends such a bourbon is still just Tasted (M).
- **Words:** the app shows **Sealed · Open · Finished**. Collectors also say "killed"; it is a search alias in the shelf filter, not a label, because "Finished" is clearer to casual users.
- **Still out:** fill level, low-bottle alerts, linking a tasting to a specific bottle.

**Why it came back:** you want to see at a glance what's open and what's still sealed, and the history of finished bottles (how long a bottle lasted) is useful taste data for the AI recommender later.

**Cases it must handle** (from the design review):
| Case | Recorded as |
|---|---|
| One bottle, unopened | 1 bottle, Sealed |
| Two of the same, one open | 2 bottles: Open + Sealed |
| Bought, opened years ago, finished last week | 1 bottle, Finished, both dates (past dates allowed) |
| Gave a sealed bottle away | Finished without opening |
| Opened by mistake in the app | Undo → Sealed |
| Finished the last one | entry moves to Tasted; bottle kept in history |
| Store pick and the regular release, both owned | 2 bottles on the same product, each with its own release |

## K. Mistakes, wishlist ratings and photos (2026-12-26)
- **Mistakes can be fixed.** People can edit or remove their own bottles and tastings, and take a bourbon off their wishlist or shelf. Removing asks first and can't be undone.
- **Removing isn't finishing.** When the last sealed or open bottle is removed, the bourbon goes back to how it was before it was Owned (Wishlist, Tasted, or not on the shelf). With a finished bottle left, it's Tasted. Without one, a rating makes it Tasted only if it wasn't on the shelf before: a rated bourbon that was on the wishlist goes back to the wishlist (decided 2026-12-27), because rating it doesn't end the search either.
- **Nothing disappears along with something else.** A bourbon with bottles or tastings can't be taken off the shelf in one go: those are removed one by one first. Taking one with that history off the wishlist makes it Tasted.
- **Rating a bourbon on the wishlist keeps it there.** Tasting it doesn't mean the search is over. Adding a bottle takes it off.
- **One photo per bottle** for now.
- **Photos aren't in the nightly backups** (2026-12-27): one lost from storage is gone. Backing them up would also keep photos people deleted.
- **"Recently added" goes by when it was added to the app,** not by the purchase date: the later of when the bourbon went on the shelf and when its newest bottle was added. Otherwise a bottle added without a date lands at the end. To turn it around: `sorted` in `src/stash/listing.rs`. Provisional default chosen by the project coordinator on 2026-12-27, not the user's answer. The user's answer wins.
- **No "/" shortcut to the search box.** Accessibility guidelines (WCAG 2.1.4) want a way to turn off shortcuts of a single key, because voice control can set them off by accident. To turn it around: `resources/js/components/search-box.tsx`. Provisional default chosen by the project coordinator on 2026-12-27, not the user's answer. The user's answer wins.

## J. Analytics: what you paid, and what it costs in a store (2026-12-22, changed 2026-12-30)
**Decision:** The analytics page (Job 7) reports money you recorded, and since 2026-12-30 also what your shelf costs **at store prices**. It never says what a bottle would sell for. F and `catalog.md` ("Not in the catalog") rule out market and resale prices.
- **At store prices** (story 7.13, approved by the user on 2026-12-30): Sealed and Open bottles, an open one in full, Finished ones never. A bottle counts for your own value, or else for the whiskey's store price × `size_ml` ÷ 750. With neither it's "not counted". `price_range` is not a price and is never turned into one.
- **It's an estimate, and looks like one:** always "About", to the dollar under $100 and to $10 from there on. Halves go up, and only the sum is rounded.
- **Store prices** are for a 750 ml bottle. They come from a list based on Iowa Liquor Products (State of Iowa, CC BY 4.0), loaded by `catalog:prices`, or from an admin. What an admin set stays when a list is loaded. The page credits the State of Iowa and says how old the oldest price is.
- **Your own value** is for one bottle and only for you: no friend, stranger or admin page shows it. It stays when the bottle is opened or finished, and is in your export.
- **Paid for what's in your stash:** the sum of `price` over bottles that are Sealed or Open. Open bottles count at full price, because fill level isn't tracked (B).
- **Last paid** (story 7.8): the `price` of the newest purchase that has one, Finished bottles included. Bottles without a purchase date count as the oldest.
- **Cost per pour:** `price ÷ (size_ml ÷ 44.36)`. A pour is 1.5 US fl oz (44.36 ml), the US standard drink, so a 750 ml bottle holds about 16.9 pours. This needs the bottle's size, so `bottles.size_ml` is added (375 / 700 / 750 / 1000 / 1750, default 750, so adding a bottle takes no extra tap).
- **Missing data is never zero:** a bottle with no price is left out and counted in a "not counted: N bottles" note under the figure. A $0 price is allowed only if you type 0 (a gift).
- **Words:** "Paid" is what you typed, "store price" is the estimate. Other labels say "Last paid" and "Cost per pour". The page never says "worth", "market" or "resale", and "value" only as "your own value".
- **Small numbers:** each chart has a minimum amount of data before it draws; below it, the chart is replaced by one line saying what to add.
- **Changed by the user on 2026-12-30:** spending by month and how long an open bottle lasts are gone. Buy again, Not tried yet, Top distilleries, Rarity mix and Best-rated styles came in their place (stories 7.8 to 7.12).
- **Bought-in whiskey is one group** in Top distilleries: "sourced (MGP)" says where a brand bought it, or that it won't say, not who made it.

**Rules out:** market or auction prices, "your collection is worth $X", price-trend lines per bourbon, and guessing a price that isn't known.

## L. The name is Bourbon Rack, for now (2026-12-27)
**Decision:** People see "Bourbon Rack" everywhere: page titles, header, login and sign-up, emails and the home screen. "Bourbon" alone means the drink.
**Changing it again:** `app_name` in `bin/project.sh` for the hosted copies, `APP_NAME` for a local one, and the names in the tests. Nobody gets logged out, because the login cookie has a fixed name.
**"Whiskey" for anything in the catalog** (2026-12-27), because it will also hold rye, Scotch and Irish: "Add a missing whiskey", "12 whiskeys match". "Bourbon" stays for styles, label rules and the name.
**Not renamed:** the repository, everything at Google, Neon and Cloudflare, the secrets, and `bourbon-export` in the export file, which other programs may read.
**Nothing gets bought** (2026-12-27): no domain, and $0 a month is the aim. The live site uses a free address (`bourbonrack.pages.dev`, chosen 2026-12-30, once it is set up; Google's until then), and reset emails start switched off (`docs/tech/before-production.md`).

## M. Friends (2026-12-27)
**Decided by the user:** friends only, no public profiles. Adding someone happens in the app. Friends is built before Analytics.
**Decided in the plan, easy to change:** everything below.
- **Usernames are how people are found.** Picking one is the choice to be findable, so nobody who already uses the app shows up by themselves. Search shows usernames only, never names, emails or numbers. Searching by name or email would tell strangers who has an account, which login and password reset avoid (story 0.1, 0.4).
- **Both say yes.** One asks, the other accepts. A share link only opens the right username, so a forwarded one gives nothing away and it can be used again.
- **What friends see:** name, username, and by switch: stash with stars and flavors (starts on), wishlist (on), written notes (off, because people wrote them when the app promised nobody could read them).
- **Never, whatever the switches say:** price, own value, the total at store prices, store, every bottle date, finished bottles, photos, email, date of birth, whiskeys that aren't approved.
- **Finished bottles stay private** because the app never shows how much or how fast someone drinks (`design.md` principle 4). For the same reason there are no leaderboards.
- **Saying no is quiet.** Nobody is told they were declined, removed or blocked. A request keeps the username it was sent to, and stays unanswered after a block.
- **No likes, comments, emails or phone notifications.** Friends has a dot.

**The redesign (2026-12-31, stories 8.7 to 8.13).** Decided by the user, with drawings of every page. What friends see doesn't change.
- **The Stats tab follows the stash switch.** It says nothing that someone couldn't count on the Stash tab, so there's no new switch. It counts whiskeys: a number of bottles or a date would say how much someone buys or drinks.
- **"You want", "New to you" and "Both own" replace "In common".** They mean the same on every page (`src/friends/compare.rs`): they own it and it's on my wishlist; they own or tasted it and it isn't on my shelf at all; we both own it.
- **"You have, they want" is only for me to see.** Nothing tells the friend, and nothing asks anyone to buy, sell or swap (F).
- **News is about whiskeys, not bottles.** "Added 24 bottles" is now "added 6 whiskeys".

**Rules out:** followers, public profiles, contact upload, feeds of strangers.

## N. Blanton's letters (2026-12-28)
**Decided by the user:** the set of letters lives in the details of a Blanton's, like a gear set in an RPG, with a small tag in the grid.
**Decided while building, easy to change:** everything below.
- **A letter belongs to a bottle,** so there's no list of loose stoppers. Every whiskey of the brand Blanton's fills the same set.
- **The two Ns are different letters.** The second one has a colon on the stopper, so it's `N:` in the app too.
- **Friends see only letters of sealed and open bottles.** More letters than bottles would tell them that some are finished (M).
- **It counts letters, never bottles,** and nothing asks people to buy or swap (`design.md` principle 4, F).

## O. Sorting and filtering the catalog (2026-12-31)
**Decided by the user**, with the plan for story 2.11.
- **Type is apart from style.** Most bourbons have the style "straight bourbon" and few plain "bourbon", so one list of styles would hide most bourbons from whoever picks Bourbon. A bourbon is what has no other whiskey's style.
- **"In my stash" is everything on the Stash page:** owned, tasted and the wishlist (`design.md`, section 6).
- **A suggestion without a style has no type** until an admin gives it one.
- **Not kept in the profile,** unlike the order of the stash. Opening Catalog starts afresh, so an old filter never hides a bottle someone looks for in a store.
- **An order can be chosen in a search too,** unlike in the stash. A new search still starts with the best match.
- **By price range, not store price.** Only admins see the store price of a whiskey in the catalog, and an order by it would tell.
- **No filter by distillery or age.** There are 168 distilleries, and the search finds them by name. Two thirds of the catalog has no age statement.

## G. Social is a later phase
**Decision:** Private at launch. *Since 2026-12-27:* friends are planned as Phase 7 (M), before Analytics.
