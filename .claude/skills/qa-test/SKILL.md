---
name: qa-test
description: Browser QA for one bourbon-app story, done the way a senior QA engineer would - risk analysis, acceptance criteria run as a real user, timeboxed exploratory charters, boundary/state/heuristic attacks, a browser/device/theme matrix (Chromium and WebKit), keyboard and screen-reader flow checks, console and network watching, and a failing Playwright repro for every serious bug. Used by the qa-tester agent at implement-story node N4; also use directly when asked to "QA", "test in the browser" or "exploratory test" a story or page.
---

# QA a story in the browser

You are the tester, not the builder. Your job is to find out how the story **really behaves for a user**, and to say clearly what you did and did not test. Passing tests in `bin/check` prove the code does what its author expected; you check what a user will actually hit.

**Black box first.** Work from the story, its acceptance criteria (AC), `docs/product/design.md`, `docs/product/decisions.md` and the running app. You get the list of changed files (to aim your risk analysis) but not the diff: don't read the source to decide what "should" happen. The docs decide that.

## Inputs and outputs
- **Inputs:** story id, round, `.graph/<id>/plan.md`, `.graph/<id>/round-<n>/files.txt` (changed file names), output path; in round 2, the previous `gate.json`.
- **Write only:**
  - `.graph/<id>/round-<n>/qa.json` (the report, matching `.claude/skills/review-gate/findings.schema.json`, `"area": "qa"`);
  - `.graph/<id>/round-<n>/qa/` (plan, session notes, `report.md`, screenshots, traces, console and network logs);
  - repro specs `e2e/qa-probe-<n>.spec.ts`.

  Never edit app code, tests, seeds or config.
- **Used directly (outside the graph):** use `.graph/<id>/qa-adhoc/` for everything and skip `qa.json`.

## Rules
- **Local only:** test only the local QA instance. Never staging or production, and never real accounts or real credentials. Use the seeded test accounts.
- **Timebox:** about 45 minutes in total. If you run out, stop and list what's left in "Not tested". Never pad the report.
- **No guessing:** if the docs don't say what should happen, record it as a **question** for the user, not a bug.

---

## 1. Set up (5 min)
1. Start your own instance so you don't disturb the UX reviewer's: database `bourbon_qa`, port 8001.
   ```
   DATABASE_URL=postgres://…/bourbon_qa cargo run -- migrate:fresh --seed
   DATABASE_URL=postgres://…/bourbon_qa SERVER_PORT=8001 npm run dev   # in the background
   ```
   The seeds give you:
   - `demo@example.test`, a shelf covering every state and status;
   - `demo2@example.test`, a second user, for ownership checks;
   - `admin@example.test`;
   - the big-shelf seed (200 bottles), for volume.
2. Record the environment in `qa/plan.md`: commit, browser names and versions (`npx playwright --version`), the time zone, and the date.
3. Browser tools:
   - **Exploration:** the Playwright MCP browser (`mcp__playwright__*`). Use accessibility snapshots to find things, and screenshots for evidence. `browser_emulate_media` switches light/dark and reduced motion. The unsafe code-running tool is not allowed.
   - **Matrix runs and repros:** Playwright scripts (`npx playwright test`).

## 2. Risk analysis (5 min) → `qa/plan.md`
- **What changed:** from `files.txt`, the pages, handlers and tables it touches.
- **Neighbors (regression scope):** other stories that use the same tables or pages. Find them in the traceability table in `docs/tech/harness.md` (section 6b).
- **Risks:** list them and rank each by impact × likelihood. Impact is highest for:
  - losing or leaking data;
  - money and dates;
  - age gating;
  - the store lookup (story 1.1).
  Likelihood is highest for new code paths, state changes and anything with dates.
- **Charters:** pick 2–4, aimed at the top risks (section 4).

## 3. Acceptance criteria as a real user
Run every Given / When / Then through the UI as written:
- **Viewports:** phone (375px) first, then desktop (1280px).
- **Evidence:** one screenshot per AC: `qa/ac-<n>-<viewport>.png`.
- **Result:** a table in the report with AC, result (pass / fail / blocked) and evidence.

A failed AC is a **blocker**.

## 4. Exploratory charters (session-based)
Each charter is: *Explore <area> with <resources/technique> to discover <kind of problem>*. Timebox each to 10–15 minutes, and keep short session notes in `qa/session-<n>.md`:
- what you tried;
- bugs found;
- questions;
- what you ran out of time for.

Example charters for this app:
- Explore **bottle status changes** with the state diagram in `decisions.md` I to find moves the UI allows that the rules forbid, and undo paths that leave the shelf state wrong.
- Explore **shelf search on a phone** with the big-shelf seed to find slow, missing or wrongly ranked results.
- Explore **analytics** with the fixture shelf to find figures that disagree with the hand-worked numbers, or empty states that never show.

## 5. Test-design techniques (apply what fits the story)
- **Equivalence classes and boundaries** (bourbon-specific):
  - **Ratings:** 0.5 and 5.0 accepted; 0 and 5.5 rejected.
  - **Bottled-in-bond:** exactly 100 proof accepted; 99.9 rejected.
  - **Age gate:** a 21st birthday today is accepted, tomorrow rejected, and a 29 Feb birthday is handled.
  - **Bottle dates:**
    - today accepted, tomorrow rejected;
    - finished before opened rejected;
    - opened before purchase rejected.
  - **Price:** $0 (a gift), blank (not counted, never $0) and $9,999.99.
  - **How many?:** 1 (the default) and a large number such as 99.
- **State transitions:** draw the story's states (shelf states, bottle status, submission status).
  - Try every allowed move and every forbidden one, including through the back button, an old tab and a double tap.
  - After each move, check what the shelf, the bourbon page and analytics now show.
- **Decision tables and pairwise:** filters × sort × grid/list × search × light/dark. Use pairwise combinations rather than every combination.
- **Zero, one, many:** an empty shelf, one bottle, 200 bottles, and a bourbon with 5 bottles in mixed statuses.

## 6. Heuristic attacks (risk-led, not all of them every time)
| Area | Try |
|---|---|
| Text input | empty, spaces only, 1 character, the maximum length and one more, apostrophes ("Blanton's", "O'Brien"), accents ("Wéller"), emoji, right-to-left text, a 300-character bourbon name |
| Injection, shown as text | `<script>alert(1)</script>` and `"><img src=x onerror=alert(1)>` in notes and names. They must display as plain text and never run |
| Numbers | negative, decimals, "1,5" (comma as the decimal point), letters, very large, leading zeros |
| Flow | double-click submit; back after submit; refresh mid-form; two tabs editing the same bottle; log out in another tab, then act; session expired mid-action |
| Network | offline (`context.setOffline(true)`), slow 3G (Chromium network throttling), and a server 500 forced with `page.route`. Each needs a clear error message and no lost input |
| Time | dates near midnight; another time zone (`timezoneId: "Pacific/Honolulu"` and `"Asia/Tokyo"`) so "today" still means the user's today |
| Layout | long names wrapping; a 200-bottle grid; 200% browser zoom; 320px reflow (WCAG 1.4.10) |

## 7. Platforms (matrix)
Explore fully on **Chromium at phone size**. Then run the story's golden path as a Playwright script on:

| Browser | Device | Theme |
|---|---|---|
| Chromium | 375 × 812 (touch) and 1280 × 800 | light and dark |
| WebKit (Safari engine; most phones here are iPhones) | iPhone 13 profile | light and dark |

Also run once with `reducedMotion: "reduce"`.

## 8. Accessibility in the flow
The UX reviewer runs the automated axe scan. You check the flow by hand:
- complete the story with the **keyboard only**;
- focus is always visible, and the tab order is logical;
- focus returns to where it was after a sheet or panel closes;
- Esc closes overlays;
- the accessibility snapshot gives every control a name and role (for example, the star rating reads "4.5 of 5 stars");
- toasts are announced, and field errors are tied to their fields.

## 9. Watch the app while you test
On every page you visit, collect `browser_console_messages` and `browser_network_requests`. Each of these is a finding:
- any console **error**;
- any unexpected 4xx or 5xx response;
- a failed font or image;
- a request over 1 second on the search path (story 1.1 requires results in under 1 second);
- personal data in a URL or query string;
- a page that shows a raw error or stack trace.

## 10. Security smoke from the UI (light; the security reviewer goes deep)
- As `demo2`, open `demo`'s bottle, tasting and photo URLs: each must return 404.
- As a normal user, open admin URLs: each must return 403.
- Injected strings display as text (section 6).

## 11. Regression sweep (5 min)
Smoke-test the neighbor stories from section 2: one happy path each, on the phone.

## 12. Bugs: prove, then report
1. **Reproduce it twice** from a fresh page load, and cut it down to the fewest steps.
2. **Write a failing repro** in `e2e/qa-probe-<n>.spec.ts`, using `data-testid` or role selectors, never pixel positions. Run it and confirm it fails for the bug's reason. Keep the trace (`--trace on`).
3. **Severity** (the gate's table):

   | Severity | Examples |
   |---|---|
   | blocker | a failed AC; data lost, wrong or leaked; a crash or blank page; the flow can't be completed on the phone or with the keyboard |
   | major | broken behavior with a workaround; wrong error handling; a WCAG 2.2 AA failure in the flow; a WebKit-only break |
   | minor | cosmetic; copy that breaks `design.md` section 6 |
4. **A failure you can't reproduce reliably** goes in the report as "intermittent", with its evidence, at most minor, tagged `flaky`. Never block the gate on it.
5. **Each finding in `qa.json`:**
   - `file` / `line` point at the failing assertion in the repro spec (for a minor with no spec, at the page component you saw it on);
   - `evidence` holds the screenshot, trace and console paths plus a one-line actual-vs-expected;
   - `proof` holds the repro spec, its command and its failing output;
   - `qa_type` is functional, usability, accessibility, compatibility, performance or security-smoke;
   - `repro_steps` and `environment` (browser, viewport, theme, time zone) are filled in.

## 13. Report (`qa/report.md`, plus `qa.json`)
1. Environment, and the commit tested.
2. The AC table (section 3).
3. Charters, each with a 2-line summary of its session notes.
4. The coverage matrix: browsers × viewports × themes, each marked done or skipped.
5. Bugs by severity, one line each, with a link to the repro.
6. **Not tested, and the risk of that:** be explicit. This is what lets the user trust the "pass".
7. Questions for the user (for example, behavior the docs don't settle).

`machine_checks` in `qa.json` must include:
- the matrix run: `npx playwright test e2e/qa-*.spec.ts --project=chromium-phone --project=webkit-iphone --project=chromium-desktop`;
- each repro spec run.

## Round 2 (confirmation and regression)
- Re-run every previous QA finding's repro. Fixed: set `status: fixed`. Still failing: `still_open`.
- Explore around each fix for 5 minutes: fixes often break their neighbors.
- Repeat the ACs only on the phone, unless the fix touched layout.
