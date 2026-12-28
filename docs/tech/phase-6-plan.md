# Phase 6 plan: analytics

Stories 7.1 to 7.7 (`../product/story-map.md`), rules in `../product/decisions.md` J. Starts from `develop` with Phase 7 in it.
P1 of `implement-phase` starts from this file. Beside it: `analytics-expected.md` (the numbers, worked out before any code) and the fixture `shelf.json`.

## The graph
```
             ┌─► Lane 1: 7.1, 7.2, 7.7 ─┐
Groundwork ──┼─► Lane 2: 7.3, 7.4 ──────┼─► merge ─► one shared review ─► fixes (≤ 2 rounds) ─► exit gate
  (alone)    └─► Lane 3: 7.5, 7.6 ──────┘
```
No lane reads what another lane writes, so there is one batch, one review and no separate phase-wide QA. Three lanes, not seven: each story is one
query and one card, and a builder costs more to start than a card costs to build.

## No new tables
Everything comes from `bottles`, `tastings`, `tasting_flavor_tags`, `flavor_tags`, `products` and `releases`. No migration, no new kind of data about people,
nothing for friends to see. So the export, deleting an account and the privacy page stay as they are.

## Groundwork (alone, first)
1. **The page:** `GET /analytics` in the `(Authenticate, never_cached)` group. No parameters and no user id. `src/http/handlers/analytics.rs` calls one function
   per story and gives `Analytics/Index` one prop each.
2. **`src/analytics/`**: `mod.rs` plus one file per story: `summary.rs`, `spending.rs`, `price_and_rating.rs`, `flavors.rs`, `bottle_life.rs`, `proof.rs`,
   `styles.rs`. Each has `pub async fn of(user: &User) -> laravel::Result<…>`, with a serialized struct agreed here. Until its lane fills it, each returns "not enough yet".
   Whatever two lanes need (today, the start of the 12 months, the proof of a bottle or tasting) is in `mod.rs`.
3. **`resources/js/types/analytics.ts`**: the shape of every prop, agreed before the lanes start.
4. **Shared chart parts** in `resources/js/components/charts/`:
   - `chart-card.tsx`: heading, one-line summary, chart, "not counted" note, "Show as table" (`<details>`, a real table with headers), or the empty line.
   - `column-chart.tsx` (7.2, 7.5, 7.6) and `ranked-bars.tsx` (7.4, 7.7), with one optional accent mark, a tooltip per mark, and keyboard access.
   - `money.ts`: whole dollars without cents, otherwise two decimals. Cost per pour always has two.
5. **Fixture:** `tests/fixtures/analytics_shelf/shelf.json`, a loader used by both the tests and the seeder, and `docs/tech/analytics-expected.md`. Copy both files as they are.
   The seeder gives the shelf to a new demo person `stats@example.test`. Its dates move so that "today" in the file becomes the real today: each bottle's first
   date moves by whole months and its other dates by the same number of days, so no length changes and the browser tests don't break as months pass.
6. **Navigation:** "Stats" between Friends and For you. Five places at 320px: at least 44px each, labels on one line. `story-6-2-coming-soon.spec.ts` lists the places.
7. **Colors:** the accent is `--primary`. The gray for the other marks is a new token `--chart-context`: `oklch(0.62 0.02 60)` light, `oklch(0.55 0.02 70)` dark.
   Checked 2026-12-28 with the dataviz validator against `--panel`: both are at least 3:1, and accent and gray are 19 or more apart for color-blind eyes.
   Its "reads gray" complaint is intended. Add them to `docs/product/design.md` section 4.
8. **Tests:** `tests/common/analytics.rs` (fixture, frozen clock, reading a prop); a test that a guest is sent to the login page; a test that a new person gets 200 and every
   empty line; `story_7_page_words`: no "worth", "market" or "resale" in the page's own text; the page takes no more queries for a big shelf than for a small one.

**Done when** `bin/check` is green and the page shows seven empty lines for everyone.

## Charts are drawn by hand, not with Recharts
`stack-options.md` named shadcn/ui Charts (Recharts). Its wrapper puts a `<style>` into the page with `dangerouslySetInnerHTML`, which `build-story` forbids and our
content security policy blocks. Bars are plain HTML and the scatter is one SVG, so there's no new dependency, and keyboard and table access are ours to get right.
Say so in `stack-options.md`. To turn it around: only `components/charts/` changes.

## Who owns which file
One owner each. A lane that needs a change in someone else's file stops and asks the main session, which makes it on `phase/6` for everyone.

| Owner | Files |
|---|---|
| Groundwork | `src/routes/web.rs`, `src/lib.rs`, `src/http/handlers/mod.rs`, `src/http/handlers/analytics.rs`, `src/analytics/mod.rs`, `pages/Analytics/Index.tsx`, `types/analytics.ts`, `components/main-nav.tsx`, `components/charts/{chart-card,column-chart,ranked-bars}.tsx`, `lib/money.ts`, `resources/css/app.css`, seeders, fixture, `tests/common/*`, `tests/analytics_page.rs`, `e2e/analytics-support.ts`, `e2e/analytics-page.spec.ts` |
| Lane 1 | `src/analytics/{summary,spending,styles}.rs`, `components/charts/{summary-tiles,spending,style-mix}.tsx`, `tests/analytics_{summary,spending,styles}.rs`, `e2e/story-7-{1,2,7}-*.spec.ts` |
| Lane 2 | `src/analytics/{price_and_rating,flavors}.rs`, `components/charts/{price-and-rating,flavors}.tsx`, `tests/analytics_{price_and_rating,flavors}.rs`, `e2e/story-7-{3,4}-*.spec.ts` |
| Lane 3 | `src/analytics/{bottle_life,proof}.rs`, `components/charts/{bottle-life,proof}.tsx`, `tests/analytics_{bottle_life,proof}.rs`, `e2e/story-7-{5,6}-*.spec.ts` |

## Settled up front
Where the stories leave a choice open. All are easy to change, and the report lists them under "Decided for now, not by the user".

**Everywhere**
- Visible words come from `design.md`: "Stats" in the navigation, "Your stats" as the heading. The address, code and docs say analytics.
- Always the logged-in person's own rows (`user_id = me`), whatever a whiskey's review status, because it's their own bottle.
- Figures are computed in SQL as exact decimals, compared and sorted before rounding, and rounded only to show. Halves round up.
- "Not counted" notes show only when the number isn't 0, with "1 bottle" and "2 bottles" right.
- A chart below its minimum shows its empty line, and its note if there is one, so people see why their bottles don't count.
- A chart with one highlighted mark uses the accent for it and gray for the rest, and says it in words. Other charts use the accent color for every bar.
  This settles 7.3's "base hue" with the rule at the top of Job 7.

**7.1** Average cost per pour is the average of the open bottles' own figures. Without an open, priced bottle that tile says so, never $0.
**7.2** The 12 months are this month and the 11 before, by the server's date. The minimum of 2 months counts inside those 12. The highest month: at a tie, the latest.
If everything was free: "You spent nothing in the last 12 months." A bottle older than that isn't "not counted".
**7.3** The median is over the plotted whiskeys. Best buy, after most stars and lowest price: by name. Dots on the same spot share one tooltip with every name. A $0 gift counts as $0.
**7.4** Same share: by name. At most 8. The minimum of 3 is for tastings at 4 stars or more that have a tag.
**7.5** "Left out" counts finished bottles without an opened date. The bottle open the longest shows even below the minimum. At a tie: by name.
**7.6** The best range counts all of someone's tastings, with the release's proof when it has one. At a tie: more tastings, then the lower range. If the best range
has no bottle on the shelf, the sentence still shows and no bar is highlighted. With no best range, every bar has the accent color.
**7.7** Every style found shows, by count and then by the name people see. Bottles whose whiskey has no style are in the note.

## Every lane
- Test names from `harness.md` 6b, plus: each acceptance criterion with its own small shelf, the fixture against `analytics-expected.md`, the minimum minus one, and person B's bottles and
  tastings never in person A's numbers. Never change an expected number to match the code: stop and tell the main session.
- Browser test: "Show as table" says the same as the chart, axe in light and dark, the tooltip by keyboard and by touch, no sideways scroll at 320px.
- Two charts per row from 1024px, one below that.

## Exit gate, on top of the usual
- Every test named in 6b for 7.1 to 7.7 exists and passes.
- `docs/tech/analytics-expected.md` is still word for word what was written before the code, or the report says what changed and why.
- `docs/tech/phases/phase-6.md`, and `architecture.md`, `harness.md`, `design.md` and `stack-options.md` say what is true now.


## Settled while building the groundwork
- **"Today" is `laravel::time::today()`**, used where it's needed. `src/analytics/mod.rs` holds no shared code: no two lanes needed the same.
- **Gravel Moon has no style**, and the database refuses an approved whiskey without one. So the loader makes it the person's own suggestion, still
  waiting for review. That also tests that review status doesn't matter. No expected number changes.
- **The fixture is compiled into the app** with the seeders, so the `Dockerfile` copies it too.
- **One chart is one stop for the Tab key** (`lib/use-marks.ts`): arrow keys, a tap or the mouse go through its marks. With 12 months on a small
  phone, a button per month would be narrower than the 24 pixels people need to hit it.
- **Marks are a list box with options.** Each option's name says it all: "March 2026: $120, 2 bottles". `MarkTooltip` shows the same, value first.
- `lib/money.ts` writes amounts, `lib/count.ts` writes "1 bottle" and "2 bottles".
- The heading is "What you love tastes like", because the page says "you" everywhere.
