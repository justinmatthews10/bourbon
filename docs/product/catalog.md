# Bourbon catalog

Our own database of bourbons and other whiskeys (see `decisions.md` A).

## Fields per product
| Field | Notes |
|---|---|
| Name | e.g. "Weller Special Reserve" |
| Brand | e.g. "W.L. Weller" |
| Distillery | text, e.g. "Buffalo Trace" or "sourced (MGP)" for NDP brands. Becomes a link to a distillery record only if the parked map returns |
| Style | one or more of: bourbon, straight bourbon, bottled-in-bond, wheated, high-rye, small batch, single barrel, cask strength. A whiskey that isn't a bourbon also has one of: rye whiskey, straight rye, Tennessee whiskey, wheat whiskey, American single malt, other American whiskey, Scotch single malt, blended Scotch, Irish whiskey, Canadian whisky, Japanese whisky, whisky from elsewhere |
| Proof | number; releases can override |
| Age | years, or "NAS" (no age statement) |
| Mashbill | corn/rye/wheat/barley %, or "undisclosed" |
| Price range | Approximate shelf price of a standard bottle: $ under $35, $$ $35 to $57.99, $$$ $58 to $100, $$$$ above $100 |
| Store price | Approximate price of a 750 ml bottle in a store, in dollars, with the day it's from. Empty when not known, never 0. Only admins see it; people see it added up in their stats (`decisions.md` J). Price range stays a field of its own, and neither is worked out from the other |
| Availability | everyday / wide / limited / allocated / discontinued. Set by the admin on approval; drives the rarity shown in the app (Common → Legendary, `design.md` section 3). `discontinued` is the top step, Legendary. It also covers yearly releases almost nobody finds, so the app never shows that word. Never derived from price |
| Description | 2–3 sentences, our own words |
| Stock image | see Images below |
| Aliases | alternate names for search and duplicate detection ("Weller SR") |
| Status | draft / approved / rejected / merged |

**Releases** (optional children of a product): batch code, year, or store/barrel pick name, plus proof override.

## Validation rules (27 CFR Part 5)
- Bottled-in-bond ⇒ exactly 100 proof, at least 4 years old.
- Straight bourbon and straight rye ⇒ at least 2 years old.
- Every whiskey ⇒ bottled at 80 proof or higher.
- Bourbon and Tennessee whiskey ⇒ made from at least 51% corn.
- An entry is a bourbon unless a style says it's another whiskey. It can't be both.
- No age statement or an undisclosed mashbill passes: unknown isn't wrong.
Entries that break a rule can't be approved without fixing.

## Adding entries: draft, then approve
1. **Claude drafts** an entry from the producer's own product page and the TTB COLA registry record. The draft lists the URLs it used.
2. **Admin reviews** in the admin screen: approve, edit, reject, or merge with an existing entry.
3. **User submissions** (story 2.5) go into the same queue. The submitter sees their entry right away; everyone else sees it after approval.
   A rejected one stays visible to its submitter only, marked "Not added to the catalog", with the admin's reason if there is one.
4. **An approved entry can be edited or merged, not rejected**, because people may have it on their shelf.
   A release that someone's bottle or rating uses can't be removed.
5. **Merging** keeps one approved entry. The other's names and releases move to it. A release without its own proof or
   availability keeps the one it had. Everyone's shelf entry, bottles and ratings move too. It can't be undone.
   The kept entry keeps its store price, or takes the other's if it has none. If an admin changed the price of either, no list fills it in later.
6. Descriptions are written fresh, never copied from producer or retailer marketing text.

**Seed:** 50 approved bourbons, then about 600 more bourbons, ryes, Scotches, Irish and other whiskeys (December 2026), then about 1,200 that were still missing, special labels included, then grow from user submissions.

Names, proofs, ages and prices of the second and third sets were matched to two public state price lists: North Carolina ABC (exact proof and shelf price) and Iowa Liquor Products (CC BY 4.0, State of Iowa). Iowa's list drops the decimals of a proof and shows what stores pay, so its prices were raised by a third, the usual gap to North Carolina's. A whiskey in neither list has the page its facts came from in its `sources`. Descriptions are our own words and haven't all been checked.

A bottle sold with a new label every year, such as Woodford Reserve's Kentucky Derby bottle, is a whiskey of its own with a release per year. Left out: flavored whiskeys, liqueurs, anything under 80 proof, stores' own barrel picks and most brands sold in one state only.

## Store prices
`data/seed/store-prices.csv` has the approximate price of 1,726 whiskeys, as of 2026-12-01. It's based on Iowa Liquor Products (State of Iowa, CC BY 4.0), or on North Carolina ABC's shelf price for one that Iowa doesn't list. Each row names a draft file without `.json`, the price, and the size it's for.

`cargo run -- catalog:prices 2026-12-01` loads it, after `catalog:import` and `catalog:approve`. The date is the day the prices are from.
- It scales a price for another size, such as 700 ml, to 750 ml.
- It finds the whiskey by the draft it was imported from, which the import remembers (`submissions.draft_file`). A merged one leads to the whiskey that was kept, unless another row is already about that one.
- It leaves out whiskeys that aren't approved and prices an admin changed, also when the admin emptied it. It says how many it loaded, skipped and didn't find.
- Running it again changes nothing. A list with a mistake in it changes nothing either.

## Images
Every product shows an image, so users never have to upload one.
1. **Licensed photo** where allowed:
   - Wikimedia Commons photos under a CC license, with credit shown.
   - Producer press/media kit images, only after written permission.
2. **Otherwise, our own drawing of the bottle** (story 2.10): the brand's shape, stopper and colors, with the name in our lettering. A special label gets our own picture in the spirit of the real one (e.g. a horse race for the Derby bottles), and a bottle made in the shape of something, such as a trout or a pig, is drawn as that. No two Legendary bottles look the same. A brand we haven't drawn gets a plain bottle, colored by style (e.g. wheated, high-rye, BiB). No copying of real labels or logos: photos are only looked at, never traced or kept.
3. **User photo** (optional): shown on that user's shelf only, also when it was attached to a suggested bourbon.

Each image stores: source URL, license, credit text, date added. Images without a recorded license are not allowed. Credits are shown on the bourbon page.

Expect most of the seed catalog to start with a drawing; licensed photos get added over time.

## Not in the catalog
- Prices that track the market or secondary market.
- Copied reviews or scores from other sites.
