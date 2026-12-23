---
name: build-story
description: Test-first build steps for one bourbon-app story in Laravel Rust + Inertia/React - failing tests, migration, model, policy, validation, handler, route, React page, Playwright step. Used by implement-story at node N2; also use directly for a small change to an existing story.
---

# Build a story (test first)

## Before coding
- Read `.graph/<id>/plan.md`.
- Read the scaffold's own skill for each layer you'll touch (in `.agents/skills/`): `writing-laravel-rust-apps`, `database-and-models`, `validation-and-input`, `auth-and-authorization`, `testing-laravel-rust-apps`, `inertia-frontend`. They match the pinned framework version; prefer them over memory. Bundled docs path: `node .agents/skills/writing-laravel-rust-apps/scripts/docs-path.mjs`.
- Only `laravel make:migration` is a documented generator. Write other files by hand, following existing files.

## Order
1. **Failing tests** for every planned test (`#[laravel::test]` HTTP tests in `tests/`, using `refresh_database`). Run them and confirm they fail for the right reason.
2. **Migration** (`laravel make:migration <name>`). It must be **expand/contract safe**: the previous app version must still work against the new schema. Add columns nullable or with defaults. Drop or rename only in a later release.
3. **Model** (`#[model]`, relationships loaded explicitly with `with`).
4. **Policy** (`#[policy]`) for anything user-owned or admin-only.
5. **Validation**: a typed, validated form struct per input. Never build a model from raw request data.
6. **Handler** in `src/http/handlers/<area>/`. Keep it thin: validate → authorize → call domain logic → return Inertia props or JSON. Domain rules (27 CFR checks, merge logic, rating display) live in plain modules with unit tests.
7. **Route** in `src/routes/web.rs` (pages) or `api.rs` (stateless).
8. **React page/components** in `resources/js/pages/` (rules below).
9. Make the tests pass. Add the Playwright step from the plan.
10. Update docs if behavior or decisions changed (`story-map.md`, `decisions.md`, `architecture.md`, `.env.example`, README).

## Rules: security
- **Every query for user-owned data is scoped to the current user** (filter by `user_id`, don't fetch then compare). A miss returns 404, not 403.
- Raw SQL only through `db::query!` with bound parameters. Never build SQL with `format!`.
- No secrets in code, tests or fixtures. New config → typed `#[env]` field + `.env.example` entry.
- Uploads: issue a pre-signed URL limited to image content types → the client strips EXIF and resizes → the server checks size and file signature on confirm → random keys → private bucket + signed read URLs.
- No `dangerouslySetInnerHTML`. Redirect targets (OAuth return URLs) must be relative paths from an allowlist.
- Don't log passwords, tokens, emails or photo URLs.

## Rules: bugs
- No `unwrap()`/`expect()`/`panic!` outside tests. Return `Result` and map errors to proper responses.
- Handle `None`/"undisclosed"/"NAS" values everywhere they can appear.
- Use database unique constraints for invariants (one shelf entry per user+product), plus a friendly error on conflict.
- Dates: store UTC; the age check compares full dates (turning 21 today counts; later this year doesn't).
- Ratings: 0.5–5.0 in 0.5 steps, validated on both client and server.

## Rules: UI/UX (WCAG 2.2 AA + Nielsen)
- Mobile first (375px), then desktop. Use shadcn/ui components before custom ones.
- Every input has a visible `<label>`; errors appear next to the field and are announced (`aria-describedby`); never rely on placeholder text alone.
- Every page has loading, empty (with the next action, e.g. "Add your first bourbon") and error states.
- Touch targets ≥ 44px; visible focus ring; everything works by keyboard (star rating included: arrow keys in 0.5 steps, announced as "3.5 of 5 stars").
- Destructive actions confirm and say what's lost. Successful actions give feedback (toast).
- Bottle status: shown as text (Sealed / Open / Finished), never by color alone; one-tap change with Undo.
- Look and words come from `docs/product/design.md`: use its tokens (no new colors), its theme level for the screen (full / light / plain), its word list, and its screen-size rules (phone, tablet, desktop with docked details). Rarity always shows its word and pips.
- Login: allow password managers and paste (WCAG 3.3.8).
- Add `data-testid` to elements the Playwright steps use.

## Rules: standards and ease of development
- `cargo fmt`, Clippy clean with the project lints, strict TypeScript (no `any`, no `@ts-ignore`).
- Functions ≤ ~60 lines, files ≤ ~400 lines. Split by architecture area.
- Use names from `docs/product/entities.md` (Product, Release, ShelfEntry, Bottle, Tasting…).
- Comments explain *why*, not what.
- No new manual setup step without updating `docker/compose.yml`, the seeders, `.env.example` and README.
- Never run plain `cargo clean`. Never change the pinned `laravel` version (that's its own PR).
