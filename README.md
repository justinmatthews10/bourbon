# Bourbon Rack

Your shelf, in your pocket: track the bourbon you own, what you paid, and what you thought of it.
Rust ([Laravel for Rust](docs/tech/laravel-rust-notes.md)) with Inertia, React, TypeScript and Tailwind.

## Set up

You need Docker, [Rust](https://rustup.rs), Node 22 and a few tools. On a Mac:

```bash
brew install jq gitleaks cargo-nextest cargo-audit cargo-deny libpq
brew link --force libpq # puts psql, which the browser tests use, where the shell finds it
```

Then, from the project folder:

```bash
bin/setup
```

## Everyday commands

| Command | What it does |
|---|---|
| `npm run dev` | Runs the app at http://localhost:8000 |
| `cargo run -- migrate:fresh --seed` | Resets your local database to the demo data (logins are in `.env.example`) |
| `cargo run -- catalog:approve` | Approves the imported bourbons listed in [data/seed/catalog-approved.json](data/seed/catalog-approved.json) |
| `cargo run -- catalog:import` | Puts the bourbons in [data/seed/catalog-drafts](data/seed/catalog-drafts/README.md) in the review queue |
| `cargo run -- catalog:prices 2026-12-01` | Loads the store prices in [data/seed/store-prices.csv](data/seed/store-prices.csv), after `catalog:import` and `catalog:approve`. The date is the day they're from |
| `bin/check --fast` | Quick checks. Also runs before every push |
| `bin/check` | Everything, including browser tests. "Done" means this passes |

## Where things are

- What we're building and why: [docs/product](docs/product/)
- How it's built, tested and deployed: [docs/tech](docs/tech/), starting with [harness.md](docs/tech/harness.md)
- Conventions for AI agents and people: [AGENTS.md](AGENTS.md)
