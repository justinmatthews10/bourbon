# Entities (product level)

Plain boxes and relationships. Not a database schema; that comes with the tech plan.

```
User ──< ShelfEntry >── Product ──< Release
  │                        │
  ├──< Bottle >────────────┘ (optionally a Release; one row per physical bottle)
  ├──< Tasting >── Product / Release
  ├──< Submission (proposed Product)
  ├──< Friendship >── User (one per pair)
  └──< Block >── User

Product ──1 Image (stock)      Bottle ──< Photo (user's own)
```

| Entity | What it is | Key fields |
|---|---|---|
| User | an account | email, name, date of birth (21+), auth provider, role (user/admin); from Phase 7: username?, what friends see (stash, wishlist, notes), feed last opened |
| Product | a bourbon in the shared catalog | see `catalog.md`; store price? with its day |
| Release | batch / year / barrel pick of a product | label, proof override |
| ShelfEntry | user's relationship to a product | user, product, state: owned / tasted / wishlist |
| Bottle | one physical bottle the user owns or owned | user, product, release?, price, own value? (only its owner sees it), store, purchase date, size (ml, default 750), **status** (sealed / open / finished), opened on, finished on, stopper letter? (only Blanton's), photo? |
| Tasting | one rating/review event | user, product, release?, date, stars (0.5–5), nose, palate, finish, flavor tags |
| FlavorTag | fixed list (~30) | name, family (sweet, fruit, spice, wood, grain, other) |
| Friendship | two people, from the first request on (Phase 7) | the pair, who asked, state: waiting / accepted / declined, taken back? |
| Block | someone a person doesn't want to be found by (Phase 7) | who blocked, who is blocked |
| Submission | a proposed catalog entry | submitted by (user or Claude draft), proposed fields, sources, review status |
| Image | stock image for a product | source URL, license, credit, kind (licensed photo / generic illustration) |

## Rules
- A user can't have the same product twice on the shelf; changing state updates the one entry.
- Rating a product not on the shelf creates a Tasted entry.
- Shelves, bottles and tastings are visible only to their owner. From Phase 7, friends see the part listed in `decisions.md` M.
- A ShelfEntry is Owned while at least one of its bottles is Sealed or Open; finishing the last one moves it to Tasted (`decisions.md` I). Its owner's stash page then lists it under Finished, not under Tasted.
- Removing the last bottle (added by mistake) puts the entry back where it was before that bottle: off the shelf, Tasted or Wishlist. If a finished bottle remains, it becomes Tasted. If only a rating remains, it's Tasted, unless it was on the wishlist: then it goes back there.
- Bottle status moves and dates follow the rules in `decisions.md` I.
- Deleting a user deletes their ShelfEntries, Bottles, Tastings and photos.
- Distillery and Visit are parked (`optional-features.md` → Parked); a product's distillery is a text field for now.
