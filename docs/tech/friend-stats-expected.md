# A friend's stats: the numbers worked out by hand

For story 8.12, written before any code (2026-12-31). `tests/friends_stats.rs` makes exactly this shelf and expects exactly these numbers.
If the app shows something else, the app is wrong, or this page is: work it out again by hand, and never copy the app's answer here.

## Robin's shelf
| | Whiskey | Distillery | Styles | Rarity | State | Bottles | Ratings, oldest first |
|---|---|---|---|---|---|---|---|
| A | Amber Finch | Quill Hollow | Bourbon, Small batch | Uncommon | Owned | 2 sealed, 1 open. One is of a release that's Epic by itself | 4.5 Caramel, Vanilla |
| B | Brass Kettledrum | Quill Hollow | Bourbon, Wheated | Rare | Owned | 1 sealed | 5 Cherry, Oak. A later day: 4 Caramel, Leather |
| C | Cedar Wren | quill hollow | Bourbon | Rare | Tasted | none | 3 Smoke. The same day, entered later: 4 Oak, Vanilla |
| D | Dusty Compass | Tern Rock | Straight rye | Epic | Owned | 1 sealed | 5 Honey, Tobacco. A later day: 3.5 Tobacco |
| E | Ember Teacup | Tern Rock | Straight rye | Epic | Owned | 1 sealed | none |
| F | Fallow Kite | sourced (MGP) | Bourbon, High-rye | Common | Tasted | 1 finished | 4, without flavors |
| G | Gravel Moon | Sourced (undisclosed) | Bourbon, Cask strength | Legendary | Tasted | none | 5 Apple, Cinnamon, Honey, Mint, Nuts |
| H | Hollow Thimble | Quill Hollow | Wheated | Legendary | Owned, **not approved** | 1 sealed | 5 Caramel, Smoke |
| I | Iron Marigold | Lowmoor | Single barrel | Epic | **Wishlist** | none | 5 Caramel, Smoke |

I was rated first and went on the wishlist later, so its rating is still there.

**The visible shelf:** A to G. H isn't approved and I is only wanted. So 4 owned (A, B, D, E), 3 tasted (C, F, G), **7 whiskeys**. Counting bottles instead would give other numbers: 3 of A, and 1 each of B, D and E.

## Flavors
The latest rating of each whiskey, if it's 4 stars or more:

| Whiskey | Latest | Its flavors |
|---|---|---|
| A | 4.5 | Caramel, Vanilla |
| B | 4 | Caramel, Leather. Cherry and Oak are of an older rating |
| C | 4 | Oak, Vanilla. Smoke is of the one entered before it that day |
| D | 3.5 | doesn't count, though it had 5 once |
| F | 4 | none |
| G | 5 | Apple, Cinnamon, Honey, Mint, Nuts |

| Flavor | Whiskeys | Count |
|---|---|---|
| Caramel | A, B | **2** |
| Vanilla | A, C | **2** |
| Apple | G | 1 |
| Cinnamon | G | 1 |
| Honey | G | 1 |
| Leather | B | 1 |
| Mint | G | 1 |
| Nuts | G | 1 |

Same count: by name. Oak (C) is ninth and doesn't show, so there's **1 more**. Nothing says Cherry, Smoke or Tobacco.

## Styles
| Style | Whiskeys | Count |
|---|---|---|
| Bourbon | A, B, C, F, G | **5** |
| Straight rye | D, E | **2** |
| Cask strength | G | 1 |
| High-rye | F | 1 |
| Small batch | A | 1 |
| Wheated | B | 1 |

Same count: by the name people see. That's 11 for 7 whiskeys, because one with several styles counts in each. Counted by bottle it would be Small batch 3.

## Rarity
| Rarity | Whiskeys | Count |
|---|---|---|
| Common | F | 1 |
| Uncommon | A. What a release of it is doesn't matter | 1 |
| Rare | B, C | **2** |
| Epic | D, E | **2** |
| Legendary | G | 1 |

That's all 7: a whiskey can't be approved without a rarity, nor without a style.

## Distilleries
| Distillery | Whiskeys | Count |
|---|---|---|
| Quill Hollow | A, B, C. Small letters make no difference | **3** |
| Tern Rock | D, E | **2** |
| Bought in or undisclosed | F, G. Whoever they bought it from | **2**, last and not ranked |

Nothing more. That's all 7.

## At most 8
Nine distilleries with one whiskey each, "Hollow 1" to "Hollow 9", show Hollow 1 to Hollow 8 and **1 more**. With only the first eight, there's nothing more. With a second whiskey of Hollow 9, that one is first with 2, and Hollow 8 is the 1 more. Equal ones go by name.

A bought in whiskey beside them doesn't take one of the 8 places, and isn't in the number of more. Without one, that line isn't there.

Flavors: a whiskey with eight of them has nothing more, and with nine there's **1 more**.
