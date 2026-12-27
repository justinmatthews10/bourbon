# Bourbon catalog

Our own database of bourbons (see `decisions.md` A).

## Fields per product
| Field | Notes |
|---|---|
| Name | e.g. "Weller Special Reserve" |
| Brand | e.g. "W.L. Weller" |
| Distillery | text, e.g. "Buffalo Trace" or "sourced (MGP)" for NDP brands. Becomes a link to a distillery record only if the parked map returns |
| Style | one or more of: bourbon, straight bourbon, bottled-in-bond, wheated, high-rye, small batch, single barrel, cask strength |
| Proof | number; releases can override |
| Age | years, or "NAS" (no age statement) |
| Mashbill | corn/rye/wheat/barley %, or "undisclosed" |
| Price range | $, $$, $$$, $$$$ (approximate retail) |
| Availability | everyday / wide / limited / allocated / discontinued. Set by the admin on approval; drives the rarity shown in the app (Common → Legendary, `design.md` section 3). `discontinued` is the top step, Legendary. It also covers yearly releases almost nobody finds, so the app never shows that word. Never derived from price |
| Description | 2–3 sentences, our own words |
| Stock image | see Images below |
| Aliases | alternate names for search and duplicate detection ("Weller SR") |
| Status | draft / approved / rejected / merged |

**Releases** (optional children of a product): batch code, year, or store/barrel pick name, plus proof override.

## Validation rules (27 CFR Part 5)
- Bottled-in-bond ⇒ exactly 100 proof, at least 4 years old.
- Straight ⇒ at least 2 years old.
- Bourbon ⇒ bottled at 80 proof or higher, and made from at least 51% corn.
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
6. Descriptions are written fresh, never copied from producer or retailer marketing text.

**Seed target:** ~300 popular, widely available bourbons, then grow from user submissions.

## Images
Every product shows an image, so users never have to upload one.
1. **Licensed photo** where allowed:
   - Wikimedia Commons photos under a CC license, with credit shown.
   - Producer press/media kit images, only after written permission.
2. **Otherwise, a generic bottle illustration** we create, colored by style (e.g. wheated, high-rye, BiB), with the bourbon's name. No copying of real labels or logos.
3. **User photo** (optional): shown on that user's shelf only, also when it was attached to a suggested bourbon.

Each image stores: source URL, license, credit text, date added. Images without a recorded license are not allowed. Credits are shown on the bourbon page.

Expect most of the seed catalog to start with the generic illustration; licensed photos get added over time.

## Not in the catalog
- Prices that track the market or secondary market.
- Copied reviews or scores from other sites.
