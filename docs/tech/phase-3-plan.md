# Phase 3 plan: the bourbon catalog

**Built already (`phase-3/catalog-foundation`):** the tables and models, the label rules (`src/catalog/label_rules.rs`), the
search query (`Product::matching`), the duplicate finder (`Product::duplicates_of`) and `catalog:import`. No pages yet.

## Stories, in order
| # | Story | Needs | Notes |
|---|---|---|---|
| 1 | **2.1** Search page and bourbon page, with the generic bottle illustration | foundation | Always chain `Product::visible_to(user)` before `matching`, and cap the search text (100 characters). No `images` row means "draw the illustration". Adding to the shelf is Phase 4 |
| 2 | **A.1** Review queue: approve, edit, reject, merge | foundation, A.0 | Before approving, run `broken_rules` on the product and on each release with its own proof. The database refuses approval without availability and a style |
| 3 | **2.5** Add a missing bourbon | 1 | Saves a draft `Product` and a `Submission` in one transaction. Reuses A.1's form fields |
| 4 | **2.2** Show releases on the bourbon page | 1 | Picking one while adding a bottle is Phase 4 |
| 5 | Photo upload straight to storage | 3 | Settles open question 1 in `harness.md`. Read `before-production.md` step 1 first |

**Waits for Phase 4**, because the shelf, bottle and tasting tables come then: 2.5's "on my shelf immediately", and A.1's merge
moving shelf entries, bottles and tastings (`story_A_1_merge_keeps_stronger_state`, `story_A_1_merge_moves_bottles`).
In Phase 3, merge moves aliases and releases.

## What can be built at the same time
- **First:** 1 and A.1. **Then:** 2.5 and 2.2. **Last:** photo upload.
- **Any time:** drafting real entries into `data/seed/catalog-drafts/`. It touches no code.

| Shared file | Who touches it | How to avoid a clash |
|---|---|---|
| `src/routes/web.rs`, `src/http/handlers/mod.rs` | all | Add lines only |
| `src/models/product.rs` | 1, A.1, 2.5 | Put new logic in `src/catalog/`, not in the model |
| `resources/js/layouts/app-layout.tsx` (navigation) | 1, A.1 | 1 adds "Catalog"; A.1 links from the admin page |
| `resources/js/types/index.ts` | 1, A.1, 2.5 | 1 adds `Product` first; the others extend it |
| Bourbon form fields | A.1, 2.5 | A.1 builds them as a component, 2.5 reuses it |
| `database/seeders/mod.rs` (sample bourbons for browser tests) | 1, A.1 | 1 adds made-up approved ones, A.1 adds made-up drafts |
| Bourbon page | 1, 2.2, 2.5 | 2.2 and 2.5 start after 1 is merged |

## Questions for you
1. **No age on the label.** A straight or bottled-in-bond bourbon with no age statement passes the age rules, since an unstated
   age is unknown, not too young. Right?
2. **Corn.** The federal rules also say bourbon is at least 51% corn, but `catalog.md` doesn't list it, so it isn't checked. Add it?
3. **Deleted accounts.** Approved bourbons stay without the person's name. Suggestions still waiting also stay in your queue
   without a name. Or should those be deleted?
4. **Rejected suggestions.** What should the person who sent it see? For now it leaves their search, and only you see it.
5. **2.5's photo.** Is it the person's own photo, or a stock image for everyone? Everyone would need a license and credit for it.
6. **Whole numbers.** Ages are whole years (1 to 50) and grains whole percentages. Is that precise enough?
7. **Import on the hosted site.** The app's container leaves out `data/`, so `catalog:import` works only locally until we add it.
