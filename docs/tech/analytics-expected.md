# Analytics: the numbers worked out by hand

From the fixture shelf `tests/fixtures/analytics_shelf/shelf.json`, with today frozen at **June 15, 2026**, written before any code (2026-12-28).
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

## 7.2 Spending, July 2025 to June 2026
| Month | Bottles | Spent |
|---|---|---|
| Jul 2025 | none | $0 |
| Aug | 10, 11 | $50 |
| Sep | 13 | $110 |
| Oct | none | $0 |
| Nov | 1, 3 | $100 |
| Dec | 9 ($0), 14 | $35 |
| Jan 2026 | 4 | $50 |
| Feb | none (7 has no price) | $0 |
| Mar | 2, 5 | **$120** |
| Apr | none | $0 |
| May | 15 | $20 |
| Jun | none | $0 |

Total $485 for 11 bottles. "You spent the most in March ($120)." Not counted: **5** (6, 7, 8, 16, 17: no price, no purchase date, or neither).
Bottle 12 (June 20, 2025) is older than the 12 months. It is left out without being in that note, because nothing is missing from it.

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

## 7.5 How long an open bottle lasts
| Bottle | Opened | Finished | Days |
|---|---|---|---|
| 10 | 2025-08-10 | 2025-08-30 | 20 |
| 17 | 2025-10-01 | 2025-10-31 | 30 |
| 11 | 2025-09-01 | 2025-10-16 | 45 |
| 13 | 2025-09-20 | 2025-12-19 | 90 |
| 12 | 2025-07-01 | 2026-01-17 | 200 |
| 16 | 2024-05-01 | 2025-05-01 | 365 |

Median: (45 + 90) / 2 = 67.5, shown as **68 days** (half a day rounds up). Bins: **1 / 2 / 1 / 1 / 1**. 30, 90 and 365 are each the first day of their bin.
Left out: **1** finished without being opened (14). Open the longest: **Cedar Wren** (6), since December 24, 2025, **173 days**.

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
