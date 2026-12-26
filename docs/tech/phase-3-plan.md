# Phase 3 plan: the bourbon catalog

**Built already (`phase-3/catalog-foundation`):** the tables and models, the label rules (`src/catalog/label_rules.rs`), the
search query (`Product::matching`), the duplicate finder (`Product::duplicates_of`) and `catalog:import`. Then stories 2.1 and A.1.

## Stories, in order
| # | Story | Needs | Notes |
|---|---|---|---|
| 1 | **2.1** Search page and bourbon page, with the generic bottle illustration | foundation | Always chain `Product::visible_to(user)` before `matching`, and cap the search text (100 characters). No `images` row means "draw the illustration". Adding to the shelf is Phase 4 |
| 2 | **A.1** Review queue: approve, edit, reject, merge | foundation, A.0 | Before approving, run `broken_rules` on the product and on each release with its own proof. The database refuses approval without availability and a style |
| 3 | **2.5** Add a missing bourbon | 1 | Saves a draft `Product` and a `Submission` in one transaction. Reuses A.1's form fields |
| 4 | **2.2** Show releases on the bourbon page | 1 | Picking one while adding a bottle is Phase 4 |

**Waits for Phase 4**, because the shelf, bottle and tasting tables come then: 2.5's "on my shelf immediately", and A.1's merge
moving shelf entries, bottles and tastings (`story_A_1_merge_keeps_stronger_state`, `story_A_1_merge_moves_bottles`).
In Phase 3, merge moves aliases and releases.

## What can be built at the same time
- **First:** 1 and A.1. **Then:** 2.5 and 2.2.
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

## Settled (2026-12-26)
- **Rejected suggestions** stay visible to the person who sent them, marked "Not added to the catalog", with the reason if given
  (`submissions.rejection_reason`, `Product::visible_to`).
- **A photo sent with a suggestion** is private to that person. It's a personal photo (2.6), so photo upload moves to Phase 4.
- **Pending suggestions of a deleted account** stay in the queue without a name.
- **Label rules:** no age statement passes. At least 51% corn is checked when the mashbill is known.
- **Precision:** whole years and whole percentages.
- **Importing** runs locally only for now. The hosted site needs it before launch: see `before-production.md`.
