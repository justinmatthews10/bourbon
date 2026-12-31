# Analytics: the numbers worked out by hand

From the fixture shelf `tests/fixtures/analytics_shelf/shelf.json`, with today frozen at **June 15, 2026**, written before any code (2026-12-28; 7.8 to 7.13 on 2026-12-30).
If the app shows something else, the app is wrong, or this page is: work it out again by hand, and never copy the app's answer here.
Bottles are named by their `n`, tastings as t1 to t11.

## 7.1 Summary
- Sealed: 1, 3, 5, 7, 9 = **5**. Open: 2, 4, 6, 8, 15 = **5**. Finished: 10, 11, 12, 13, 14, 16, 17 = **7**.
- Paid for what's on the shelf: 40 + 30 + 60 + 50 + 90 + 70 + 0 + 20 = **$360**. Not counted: **2** (7 and 8 have no price). Bottle 9 cost $0 and is counted.
- Cost per pour, `price x 44.36 / size`:

| Bottle | Sum | Per pour |
|---|---|---|
| 2 | 30 x 44.36 / 750 | 1.7744 |
| 4 | 50 x 44.36 / 750 | 2.9573 |
| 6 | 70 x 44.36 / 1000 | 3.1052 |
| 15 | 20 x 44.36 / 375 | 2.3659 |

  Average: 10.2028 / 4 = 2.5507, shown as **$2.55**. Not counted: **1** open bottle (8).

## 7.13 At store prices
Written on 2026-12-30, before the code. Store prices for 750 ml: A 45, B 62, C 80, D 75, E none, F 30, G none, H 50, I 120. Own values: bottle 5 = 150, bottle 9 = 90.

| Bottles | Counts for |
|---|---|
| 1, 2 (A) | 45 + 45 |
| 3, 4 (B) | 62 + 62 |
| 5 (C) | its own 150 |
| 6 (C, 1000 ml) | 80 x 1000 / 750 = 106.67 |
| 7 (D) | 75 |
| 8 (E) | not counted |
| 9 (E) | its own 90 |
| 15 (G) | not counted |

Sum: 635.67, shown as **About $640**. Not counted: **2** (8 and 15). Own values: **2** (5 and 9). Paid stays $360.

## 7.3 Rating vs price paid
Average price over all bottles with a price, Finished included. Average stars over all tastings.

| Whiskey | Prices | Average price | Stars | Average |
|---|---|---|---|---|
| Ember Teacup | 0 | $0 | 2.5 | 2.5 |
| **Fallow Kite** | 25, 25 | **$25** | 3.5 | **3.5** |
| Gravel Moon | 35, 20 | $27.50 | 3 | 3.0 |
| Amber Finch | 40, 30 | $35 | 4, 3 | 3.5 |
| Brass Kettledrum | 60, 50 | $55 | 4.5, 4.5 | 4.5 |
| Dusty Compass | 55 | $55 | 4.5 | 4.5 |
| Cedar Wren | 90, 70 | $80 | 4, 5 | 4.5 |

**7 dots.** Median price: the 4th of 7 = **$35**. At or below it: Ember Teacup, Fallow Kite, Gravel Moon, Amber Finch. The most stars there are 3.5, twice, and the
cheaper one wins: **Fallow Kite, $25, 3.5 stars**. Not plotted: **1** rated but never priced (Hollow Thimble). Iron Marigold was never rated, so it isn't in the note.
Brass Kettledrum and Dusty Compass lie on exactly the same spot, and both names must be readable.

## 7.4 What I love tastes like
At 4 stars or more: t1, t3, t4, t5, t6, t7, t11 = **7**, of which **6** have tags (t6 has none).

| Tag | On | Share |
|---|---|---|
| Caramel | t1, t3, t4, t5 | 4/7 = 57% |
| Honey | t3, t11 | 2/7 = 29% |
| Oak | t4, t7 | 2/7 = 29% |
| Vanilla | t1, t11 | 2/7 = 29% |
| Apple | t11 | 1/7 = 14% |
| Cherry | t5 | 1/7 = 14% |
| Leather | t7 | 1/7 = 14% |
| Nuts | t7 | 1/7 = 14% |

Same share: by name. Tobacco (t7, 1/7) is ninth and doesn't show. Note: "6 of 7 top-rated tastings have tags".

## 7.6 Proof spread
| Bin | Bottles on the shelf | Count | Tastings | Average stars |
|---|---|---|---|---|
| under 90 | none | **0** | t9 (86), t11 (80) | 3.75 |
| 90–99 | 1, 2 (90), 15 (99.5) | **3** | t1, t2, t10 | 3.33 |
| 100–109 | 3, 4 (100), 6 (107) | **3** | t3, t4, t5 | **4.33** |
| 110–119 | 7 (115) | **1** | t7 | 4.5, but only one tasting |
| 120–129 | 5 (Batch 2, 121.3), 8, 9 (125.4) | **3** | t6 (Batch 2), t8 | 3.75 |
| 130+ | none | **0** | none | none |

"Your best-rated range: 100–109 proof (4.3★)". Tastings of any whiskey count, whether it's on the shelf or not.

## 7.7 Style mix
The 10 bottles on the shelf: 1, 2, 3, 4, 5, 6, 7, 8, 9, 15.

| Style | Bottles | Count |
|---|---|---|
| Bourbon | all but 15 | 9 |
| Wheated | 3, 4, 5, 6 | 4 |
| Bottled-in-bond | 3, 4 | 2 |
| Cask strength | 8, 9 | 2 |
| High-rye | 8, 9 | 2 |
| Small batch | 1, 2 | 2 |
| Single barrel | 7 | 1 |

Same count: by the name people see. Not counted: **1** (15, whose whiskey has no style).

## 7.8 Buy again
Stars of 4.0 or more, and at most 1 bottle on the shelf.

| Whiskey | Stars | On the shelf | Last paid |
|---|---|---|---|
| **Dusty Compass** | 4.5 | 1 (7): "1 left" | $55 for 12, because 7 has no price |
| **Hollow Thimble** | 4.0 | none, and never had one: "Not in your stash" | nothing |

Not in the list: Brass Kettledrum and Cedar Wren have 4.5 stars but 2 bottles each, and Amber Finch has 3.5 stars.

## 7.9 Not tried yet
The 6 whiskeys on the shelf are Amber Finch, Brass Kettledrum, Cedar Wren, Dusty Compass, Ember Teacup and Gravel Moon. All have a rating, so **0 of 6**: "You've rated every
whiskey in your stash."

## 7.10 Top distilleries
| Distillery | Bottles on the shelf | Count | Stars of all ratings | Average |
|---|---|---|---|---|
| Quill Hollow | 1, 2, 3, 4, 5, 6 | **6** | 4, 3, 4.5, 4.5, 4, 5 = 25 / 6 | 4.17, shown as **4.2** |
| Tern Rock | 7, 8, 9 | **3** | 4.5, 2.5 | **3.5** |
| Bought in or undisclosed | 15 | **1** | 3.5, 3 | 3.25, shown as **3.3** |

Lowmoor and Cinder Vale have nothing on the shelf.

## 7.11 Rarity mix
| Rarity | Bottles on the shelf | Count |
|---|---|---|
| Common | 6 | 1 |
| Uncommon | 1, 2 | 2 |
| Rare | 3, 4, 7 | 3 |
| Epic | 5 (Batch 2 has its own), 8, 9 | 3 |
| Legendary | none | 0 |

Not counted: **1** (15, whose whiskey has no rarity).

## 7.12 Best-rated styles
| Style | Rated whiskeys | Average |
|---|---|---|
| Wheated | Brass Kettledrum 4.5, Cedar Wren 4.5 | **4.5** |
| Bourbon | Amber Finch 3.5, Brass Kettledrum 4.5, Cedar Wren 4.5, Dusty Compass 4.5, Ember Teacup 2.5 = 19.5 / 5 | **3.9** |

Every other style has fewer than 2 rated whiskeys. Not counted: **1** rated whiskey without a style (Gravel Moon).
