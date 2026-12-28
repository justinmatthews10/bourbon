# Phase 6 report: analytics

Built and reviewed on `phase/6` on 2026-12-28. The user approved merging it and putting it on the live site
the same day, together with the Blanton's letter tracker (story 2.9), knowing that nobody independent looked at the review fixes.

## What it adds
"Stats" in the navigation opens a page with seven parts: what your shelf cost and the cost per pour (7.1), spending by month (7.2), rating against
price with your best buy (7.3), flavors of what you love (7.4), how long a bottle lasts (7.5), proof (7.6) and style mix (7.7).
Each chart has one sentence that says what it shows, a table with the same numbers, and a note about what isn't counted.

## How it is built
```
page (pages/Analytics/Index.tsx) ◄─ handler (src/http/handlers/analytics.rs) ◄─ src/analytics/, one file per part ◄─ bottles, tastings
        └─► components/charts/, one card per part, drawn with ColumnChart, RankedBars or dots
```
- **Following one tap:** you press Stats → `GET /analytics` → `analytics.rs` asks each file in `src/analytics/` for its part → the database counts only
  your own rows and rounds last → each card draws its part, or says what to add when there's too little.
- **Computed on every visit, nothing stored.** So it can't be out of date. The alternative, keeping totals ready, would be faster for huge shelves
  and one more thing to keep right.
- **Charts are drawn by hand** (`stack-options.md` says why). `lib/use-marks.ts` handles mouse, finger and keyboard for all of them, so a mistake there
  shows in all of them.

## Checks
- The full check passes with story 2.9 included: 578 server tests and 906 browser tests, in Chromium (phone and desktop) and WebKit (iPhone).
- The fixture shelf gives every number in `analytics-expected.md`, which was worked out by hand before the code and never changed.

## Review
One round by five independent reviewers. **The fixes had no second review**: the user asked to finish with little usage left. They have tests.

| Reviewer | Blockers, majors, minors |
|---|---|
| Security | 0, 0, 0 |
| Bugs | 0, 1, 2 |
| Browser QA | 0, 2, 2 |
| Design | 0, 2, 3 |
| Standards | 0, 2, 3 |

**Fixed:** a page that went blank after Back when a chart had fewer dots than before; tooltips that ignored Escape and vanished under the mouse; a mark
chosen by keyboard that was off the screen when zoomed in, or lost to a resting mouse in Safari's engine; names of marks that left out the text shown; a tie between proof
ranges that could go to the wrong one; Home and End after Escape; one very long function; and a wording check that skipped some text. **Open:** the minor ones in `followups.md`.

## Not tested
A real phone, real Safari, a real screen reader, voice control, the Docker image, slow connections, two tabs at once, planted mistakes in all of the code, and how fast it is
with thousands of bottles.

## Decided for now, not by the user
All of `phase-6-plan.md`, "Settled up front" and "Settled while building the groundwork". The ones people will notice:
- A pour is 1.5 oz. Without any prices the money tiles say "No prices yet", not $0.
- Spending covers this month and the 11 before. A bottle without a price or date is in "Not counted", however old.
- The best buy has the most stars among whiskeys at or below your middle price. A tie goes to the cheaper one.
- Flavor shares are of all tastings with 4 stars or more, also those without flavors.
- The best proof range counts all your tastings, also of bottles that are gone, and needs 2.
- The wording of every sentence, note and empty card that isn't in the stories.
- In dark mode the main chart color is slightly lighter than the chart color check likes. It's the app's own main color, and contrast is fine.
