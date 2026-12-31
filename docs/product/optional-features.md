# Optional features (ideas only)

None of these are planned or scheduled. Pick any later and it gets its own stories and acceptance criteria in `story-map.md`.

| Idea | What it is |
|---|---|
| AI recommendations | Assistant that reads your ratings/reviews and suggests catalog bourbons with reasons (direction already chosen in `decisions.md` E) |
| Barcode scan | Add a bottle by scanning its UPC with the phone camera (Open Food Facts lookup, our catalog as fallback) |
| Badges / achievements | Reward variety, never volume (`design.md` principle 4): e.g. taste 10 bottled-in-bonds, taste all 8 styles, write 20 tasting notes |
| Wishlist hunt mode | Note where and when you saw a wishlist bottle and its price |
| Blind tasting / flights | Set up a flight, rate blind, then reveal |
| CSV import | Bring in a collection from a spreadsheet or another app |
| Offline lookup | Search your shelf in stores with no signal |
| Infinity bottle | A log of a blend you keep topping up, with its proof and what's in it. Plan: `infinity-bottle-plan.md` |

## Parked: distillery map and visit checklist (parked 2026-12-22)
Designed and scheduled until 2026-12-22, then taken out of the MVP (`decisions.md` D). Kept here whole so it can come back without redesign.

**Why parked:** ship the core shelf and tasting app sooner; bottle status (`decisions.md` I) took its slot.
**What would bring it back:** you choose it after launch; or users ask for it; or you plan a Kentucky trip and want it. It needs no change to the shelf or tasting design.

**Stories (as they were, numbers reserved):**
- Job 4, *plan a Kentucky trip*: **4.1** interactive map (pan, zoom, pins visited / not visited; every row of `distilleries-ky.csv` at the right spot; works by touch). **4.2** distillery card on pin tap (name, photo, address, website, tour info, Trail badge, Mark visited). **4.3** filters (Trail members, visited, not visited). **4.4** list view as a checklist, same filtered set as the map.
- Job 5, *check off a visit*: **5.1** mark visited with any past date, notes, photos (EXIF/GPS stripped; a 2019 visit can be logged today; pin changes color at once). **5.2** multiple visits. **5.3** progress counters, "X / Y Trail distilleries" and "X / Y Kentucky", updated on add/remove.
- **A.2** admin edits distilleries (fix details, add, close).
- Later ideas tied to it: trip planner with routes; distilleries in other states; badges such as "Bourbon Trail complete".

**Data:** ~70 Kentucky distilleries in `data/seed/distilleries-ky.csv`, built from the Kentucky Distillers' Association Bourbon Trail member list, cross-checked with the TTB Distilled Spirits Plant permittee list (Kentucky only, no bottler-only or warehouse permits, geocoded). Data test: every row inside Kentucky's bounding box, unique names, Trail count matches the KDA count in the file header. Honor-system visits, no GPS check-in.

**Tech (as planned):** tables `distilleries` (lat, lng, trail_member, status) and `visits`; `photos` also attach to visits; `distilleries:import` command and seeder; MapLibre GL JS via react-map-gl, base map from a Protomaps `.pmtiles` extract of Kentucky in `bourbon-public`; all pins sent as page props and filtered in the browser. Tests: Playwright waits for MapLibre's `idle` event and checks pins by `data-testid`; UX rule: every pin action also reachable from the list view. It was Phase 5 (one phase of work).

**When it returns:** `products.distillery_name` (text) gets an optional `distillery_id` link, added as a new column (expand/contract), with the text kept.
