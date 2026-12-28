# Tech stack options

## DECISION (2026-12-12)
**Laravel Rust + Inertia + React + TypeScript, on Google Cloud Run, with Neon Postgres and Cloudflare R2.** The test build was skipped by choice, so the open questions (phone-app API tokens, photo uploads to R2) get answered during the first build steps. If either is blocked, the fallback is still Laravel PHP with the same frontend.

**Frontend:**
| Piece | Choice | Why |
|---|---|---|
| Glue between server and pages | Inertia v3 | Laravel Rust's default. Server routes hand data straight to React pages, so no separate API is needed for the website. |
| UI library | React 19 + TypeScript | Default scaffold. The skills carry over to the Expo phone app later. |
| Styling | Tailwind CSS v4 | Default scaffold. |
| Components | shadcn/ui (copy-in components on Tailwind) | Buttons, forms, dialogs, tabs without a heavy dependency. Flux UI for React is still beta. |
| Charts | Drawn by hand, in `resources/js/components/charts/` | Chosen over shadcn/ui Charts (Recharts) in Phase 6: its wrapper puts a `<style>` into the page, which our security policy blocks. Bars are plain HTML and the one scatter chart is SVG, so there's no extra package. |
| Build tool | Vite (scaffold default) | |

Not chosen: server-rendered MiniJinja views + htmx. Simpler, but a worse fit for a rich interactive UI and the future React Native app.

*2026-12-22: the distillery map is parked (`docs/product/decisions.md` D). The comparison below is the record of the 2026-12-12 choice and still mentions it; the map tech it would use is kept in `optional-features.md` → Parked.*

---

Date: 2026-12-12. Inputs from you: pick the best language and learn it (not what you know); free or near-free hosting; native phone app later.

## What every option must handle (from `docs/product/`)
- Login with email/password + Google; 21+ age gate.
- Normal create/read/update/delete for shelf, tastings, visits, catalog.
- Interactive map of ~70 distilleries.
- Photo uploads (user bottle photos, visit photos, stock images).
- Admin approval screens for the catalog.
- An API the future phone app (and future AI tool) can use.
- Tests that one command can run (the harness).

## Parts that are the same in every option
- **Database:** PostgreSQL. Free hosted: Neon or Supabase free tiers.
- **Photo storage:** S3-compatible object storage. Cloudflare R2 has a free tier with no download fees.
- **Map:** MapLibre GL JS (open source) drawing free vector map tiles: Protomaps (a single map file we host on R2) or a MapTiler free key. Pins come from our distillery table.
- **Future phone app:** Expo (React Native), calling our API. React skills from the web app carry over.
- **Future AI recommender:** a server-side call to the Claude API with the user's export JSON.

---

## Option 1: Laravel Rust (beta) + Inertia + React
Laravel's new framework written in Rust, released as a public beta on 2026-12-01. It follows the same conventions as Laravel PHP.
- **Frontend:** React 19 + TypeScript + Inertia + Tailwind by default.
- **Database:** Postgres/SQLite/MySQL via SQLx. Migrations are compiled into the app.
- **Built in:** Google OAuth, sessions, validation, queues, tests that boot an in-memory app, a scaffolded `CLAUDE.md`/`AGENTS.md` plus 8 agent skills.
- **Strengths:** The compiler checks column names, relationships, validated inputs, and auth checks before code runs. That catches whole classes of bugs, which matters when Claude writes most of the code. It ships as one fast binary with low memory needs, so it runs on a tiny server. Rust is the most "learn it once, use it everywhere" language here.
- **Risks:**
  - It's 11 days old, version 0.x. Breaking changes are expected before 1.0 (Laravel says about 6–8 weeks of beta).
  - Not documented in what I read: API tokens for a phone app, photo upload handling and S3 details. Livewire isn't supported (not needed here).
  - Small package ecosystem: no Filament-style admin panel, so admin screens get built by hand.
  - Rust is the hardest language here to learn. Builds take ~1 minute.
  - Hosting price on Laravel Cloud isn't published in what I read. Self-hosting the binary on a free or ~$5 VM works.
- **Free-ish hosting:** binary on Oracle Cloud Always Free VM or a ~$5 VPS, plus Neon Postgres plus R2.

## Option 2: Laravel PHP (current stable) + Inertia + React
The mature original framework.
- **Strengths:** 10+ years of packages. Socialite (Google login), Sanctum (phone-app API tokens), file storage with S3/R2, and **Filament** (a ready-made admin panel, ideal for catalog approval). Huge docs and community.
- **Risks:** PHP's type checking is weaker than Rust's or TypeScript's, so more bugs are found at runtime. Hosting PHP for free is harder than hosting a binary.
- **Note:** It uses the **same Inertia + React frontend** as Option 1, and the same conventions.

## Option 3: Next.js + TypeScript + Supabase
One language (TypeScript) everywhere. Supabase supplies Postgres, auth (Google), file storage, and row-level security.
- **Strengths:** Most free (Vercel hobby plus Supabase free tier). Shares TypeScript code and types directly with a future Expo phone app. Largest ecosystem; Claude is very fluent in it.
- **Risks:** You assemble more pieces yourself (validation, admin screens, background jobs). Supabase's free tier pauses inactive projects. Less "batteries included" structure than Laravel.

## Option 4: Ruby on Rails 8 + Hotwire
- **Strengths:** Very productive, batteries included (auth generator, Active Storage, Solid Queue). One-command deploys with Kamal.
- **Risks:** Ruby is a less common language to learn today. Hotwire's server-rendered UI doesn't carry over to a React Native phone app.

## Option 5: Django (Python) + React
- **Strengths:** Python is widely useful (AI and data work). Django has a built-in admin panel, a mature ORM, and Django REST Framework for the phone API.
- **Risks:** Two languages (Python plus TypeScript for React). Weaker type safety. Usually a separate frontend build.

---

## Comparison
| | Laravel Rust | Laravel PHP | Next.js + Supabase | Rails 8 | Django + React |
|---|---|---|---|---|---|
| Maturity | Beta (Dec 2026) | Very mature | Mature | Very mature | Very mature |
| Catches bugs before running | ★★★★★ | ★★ | ★★★★ | ★ | ★★ |
| Batteries included | ★★★★ | ★★★★★ | ★★ | ★★★★★ | ★★★★ |
| Admin panel out of the box | No | Filament | No | No (gems) | Yes |
| Phone-app API story | Unclear (beta) | Sanctum | Supabase auth | Good | DRF |
| Free hosting | Good (tiny binary) | Harder | Best | OK | OK |
| Language learning value | Very high, steep | Medium | High | Low–medium | High |
| Long-term risk | Beta churn | Low | Low | Low | Low |

## Recommendation
**Laravel Rust + Inertia/React + Postgres, after a 2-day spike that proves the risky parts.**

Why:
- It best matches "pick the best language and learn it."
- Compile-time checks give a strong safety net when Claude writes most of the code.
- It's cheapest to host as a single binary.
- It scaffolds its own `CLAUDE.md` and agent skills, which is a head start on the harness.
- The beta risk has a limit: the React/Inertia frontend and Laravel conventions are the same as Laravel PHP. If the spike fails, we switch to Option 2 and keep the frontend and the design.

**Spike (pass/fail before committing):**
1. Google login and email/password login work end to end.
2. Uploading a photo stores it in Cloudflare R2, and it shows on a page.
3. An API route accepts a token from a non-browser client (curl, standing in for the phone app).
4. A MapLibre map page renders pins from the database.
5. The app deploys to a free/~$5 host with Neon Postgres, and `migrate` runs there.
6. One `#[laravel::test]` HTTP test plus one browser end-to-end test pass in CI.

Any of 1–3 failing with no clear fix in the docs → fall back to **Laravel PHP** (Option 2).
If you'd rather avoid beta risk entirely → **Next.js + Supabase** (Option 3) is the lowest-risk, most-free pick.

## Hosting Laravel Rust for free (checked 2026-12-12)
| Host | Cost | Catch |
|---|---|---|
| **Google Cloud Run** (recommended) | $0 within the monthly free allowance (2M requests, 180k vCPU-seconds) | Needs a billing account (card). Scales to zero when idle; a compiled Rust binary wakes in about a second. Set a $1 budget alert. |
| Oracle Cloud Always Free VM | $0, always on | Needs a card. You manage the server (updates, Docker, HTTPS). Free Arm allowance reportedly cut in 2026. |
| Render free web service | $0 | Sleeps after 15 min idle, ~1 min to wake; free bandwidth reportedly cut to 5 GB/month. |
| Laravel Cloud | $5/month Starter (includes $5 usage credit; first month free) | Not free. Runs Rust apps natively and scales to zero. Custom domain reportedly needs the $20 Growth plan. Easiest option, and a good upgrade path later. |

**Plan:** Cloud Run (app binary in a small container) + Neon free Postgres + Cloudflare R2 free storage = $0 at hobby traffic.
**Scale-to-zero caveat:** with no server running, Laravel's scheduler and queue worker don't run continuously. The MVP needs neither. If needed later, use Google Cloud Scheduler (free for 3 jobs) to call an endpoint, or move to Laravel Cloud.
**Add to the spike:** step 5 deploys to Cloud Run specifically.

## Sources
- Laravel blog, "Introducing Laravel for Rust": https://laravel.com/blog/introducing-laravel-for-rust
- InfoQ, Laravel Rust beta: https://infoq.com/news/2026/12/laravel-rust-beta
- Flavio Copes, guide to Laravel Rust: https://flaviocopes.com/laravel-rust/
