# Design philosophy

**The idea in one line:** your bourbon collection, presented the way an RPG presents your gear. Your bottles sit in a **stash**, each bourbon opens as an **item tooltip** of real label facts, and the bottles you're after go on your **wishlist**, styled like a quest list. The fantasy sits around the edges; the jobs in `story-map.md` stay fast and plain.

Prototype: [`docs/design/prototype.html`](../design/prototype.html) (open it in a browser at phone width).

The genre influences are classic fantasy MMOs: item rarity tiers, tooltip line order, bag grids, quest logs and gold-trimmed panels. **We borrow the conventions, never the assets.** See "Homage, not copy" below.

---

## 1. Principles (each one settles real arguments)

1. **We choose the lookup over the lore.** Search and the list view are plain, instant and readable in a bright store: no ornament, animation or theme words on that path. *Settles:* story 1.1's search results are a plain list with the state in words, even inside the stash. The stash grid is a second view, never the only one.
2. **We choose real facts over fake stats.** A tooltip shows only what's on the label or in your own records (style, proof, age, mashbill, your bottles, your rating). There are no invented stats like "+5 Warmth". *Settles:* the tooltip's lines and their order come straight from `catalog.md` and `entities.md` (section 4).
3. **We choose scarcity over price.** Rarity means *how hard a bottle is to find*, never what it costs. *Settles:* rarity comes from a new catalog field, **Availability**, not from Price range. That way the "best buy" in analytics story 7.3 can be a Common bottle, and nothing implies that expensive means better (`decisions.md` J).
4. **We choose variety over volume.** Progress and achievements reward trying different things (styles, proofs, distilleries, writing tasting notes), never drinking more, faster or more often. *Settles:* no streaks or "bottles finished" counts. The "25 bottles finished" badge idea is replaced with "Taste all 8 styles".
5. **We choose words over color.** Every rarity, status and state carries its word (and rarity also shows 1–5 gem pips), so the theme works in grayscale, for color-blind users and with a screen reader. *Settles:* the color-blind check in section 5 fails for the genre's color set, so color can never carry rarity alone.
6. **We choose plain where it matters.** Anything about identity, age, money, privacy, deleting things or errors gets plain screens and plain words, with no jokes. *Settles:* the age gate, account deletion and error messages never say "quest" or "adventurer".
7. **We choose homage over copy.** We use only genre conventions, with our own names, fonts, art and wording. *Settles:* we say "Stash", not "Bags". Banned terms are listed in section 6.

---

## 2. Where the theme goes

**Full** = trim, rarity, Cinzel headings, game vocabulary. **Light** = parchment surfaces and fonts, but plain layout and words. **Plain** = standard components, no flavor.

| Screen (story) | Level | Why |
|---|---|---|
| Stash grid (1.x view) | Full | The fun view of your collection |
| Shelf search and list (1.1, 1.2) | Light | Principle 1: the store lookup must be instant |
| Bourbon detail = item tooltip (2.x, 3.3) | Full | Principle 2: real facts, presented as loot |
| Wishlist (2.1, 2.4) | Full | Moving a bottle to Owned is the "found it" moment |
| Add bottle flow (2.1–2.3, 2.5) | Light | A form; only the confirmation toast is themed |
| Bottle status: open / finish / undo (2.7) | Light | Fast taps; the word is the status |
| Rate and review (3.1, 3.2) | Light | Writing notes needs calm, not chrome |
| Friends: cards, requests, search, news (8.7, 8.8, 8.13) | Light | News and answers have to be quick to read. Bottles are drawn as slots, as in the stash |
| A friend's stash (8.10) | As your own stash | The same grid, list and search, without buttons that change it |
| A friend's stats, and "You and Robin" (8.11, 8.12) | Light | Lists and charts, as on the Stats page |
| Username and what friends see (8.1, 8.9) | Plain | Principle 6: privacy |
| Stats page (7.x) | Light | Gold-trimmed header; charts follow the dataviz rules, and rarity colors are never used for chart series. Its two lists show whiskeys as the stash list does |
| Sign up, log in, age gate, reset (0.1–0.4) | Plain | Principle 6 |
| Profile, export, delete account (0.3, 6.1) | Plain | Principle 6 |
| Errors and validation messages | Plain | Principle 6 |
| Admin (A.x) | Plain | A tool for you, not part of the fantasy |
| "Recommendations: coming soon" (6.2) | Light | A teaser |

---

## 3. Checking each metaphor

| Metaphor | What it could teach | Verdict |
|---|---|---|
| Rarity from price ($–$$$$) | Expensive = better; it fights the "best buy" chart | **Changed:** rarity from Availability (below) |
| Rarity from availability | Hard to find = special | **Kept.** This is how collectors actually talk ("allocated", "unicorn") and it doesn't rank taste |
| Stash | Your collection | Kept |
| Item tooltip | A bottle as a thing with facts | Kept; real facts only |
| "Sell price: none" | The app doesn't trade (`decisions.md` F) | Kept as a one-line joke on Common items only |
| Wishlist styled as a quest list, "0 / 1 found" | Wishlist as a quest | Kept. "Seen at…" notes stay an optional feature, not MVP |
| Achievements for bottles finished | Drink more | **Dropped** (principle 4) |
| Achievements for variety | Explore styles, write notes | Kept for later (not MVP) |
| Levels / XP | Grind, drink to level up | **Dropped** |
| Stats page as a character sheet | Your taste profile | Kept as a light touch: "Your stats", no XP |

**Availability → rarity** (new catalog field, set by the admin on approval; see `catalog.md`):

| Rarity | Availability | Examples of the idea |
|---|---|---|
| Common | On most shelves, any time | Flagship releases |
| Uncommon | Most good stores carry it | Single barrels, BiB lines |
| Rare | Limited or seasonal release | Annual small batches |
| Epic | Allocated: lottery, waitlist, one per customer | Famous allocated names |
| Legendary | Nearly impossible: no longer made, made once, or a yearly release almost nobody finds | Old bottlings, one-off releases, Old Forester Birthday Bourbon (the user's choice) |

Store and barrel picks inherit the product's rarity unless the admin sets the release higher.

---

## 4. Look

**Mood:** parchment and oak by day, a candle-lit cellar by night. Light mode is designed first, because the main job happens in bright stores. Dark mode follows the phone's setting, unless someone chooses light or dark on their profile page (story 0.5).

**Fonts** (free Google Fonts, two families only, so pages load fast):
- **Cinzel** (400/500) for item names, page titles and achievement names: it gives a carved, Roman-inscription fantasy feel with no ties to any game's typeface. It's capitals only, so it's used only for short text at 16px and up.
- **Inter** (400/500) for everything else, including all numbers (with `font-variant-numeric: tabular-nums`, so proof and prices line up). Flavor quotes use Inter italic in gold.

**Shapes:** panels have 2px trim borders with 8px radius. Bag slots are 52px squares (above the 44px touch minimum) with a 2px rarity-colored border. There are no textures, images of stone or wood, glows or drop shadows: the trim and colors do the work, which keeps pages fast and avoids the "cheap game skin" look.

**Sorting (story 1.3):** one "Sort" control beside the Grid / List switch, using plain words: Recently added, Name A–Z, My rating, Rarity, Proof, Open first. Sorting the stash is a nod to the genre's "sort bags" button, but the labels stay plain. Search results ignore it and keep relevance order (principle 1).

**Motion:** 150ms fades only. Nothing moves on the search path (principle 1). `prefers-reduced-motion` turns motion off.

### Tokens (OKLCH for Tailwind v4 `@theme`; hex shown for reference)

| Token | Light | Dark |
|---|---|---|
| `--bg` | oklch(0.95 0.022 85) #f5eede | oklch(0.17 0.012 60) #130e0a |
| `--panel` | oklch(0.985 0.012 85) #fefaf1 | oklch(0.22 0.018 60) #211912 |
| `--slot` | oklch(0.91 0.025 80) #eae0cf | oklch(0.14 0.01 60) #0c0806 |
| `--ink` | oklch(0.27 0.03 55) #322318 | oklch(0.93 0.02 85) #eee7d9 |
| `--ink-muted` | oklch(0.47 0.035 60) #6a5647 | oklch(0.74 0.03 80) #b5a996 |
| `--trim` (borders only) | oklch(0.57 0.11 72) #9f6b1e | oklch(0.7 0.11 78) #c49548 |
| `--gold-text` | oklch(0.47 0.09 70) #7b5117 | oklch(0.8 0.11 82) #e1b767 |
| `--primary` (one main button per screen) | oklch(0.43 0.11 45) #7f3812 | oklch(0.78 0.12 72) #e7aa5b |
| `--on-primary` | oklch(0.985 0.012 85) #fefaf1 | oklch(0.17 0.012 60) #130e0a |
| `--chart-context` (the gray of charts, beside `--primary`) | oklch(0.62 0.02 60) | oklch(0.55 0.02 70) |
| `--destructive` (error text and borders) | oklch(0.5 0.19 27) | oklch(0.72 0.17 27) |
| `--tip-bg` (tooltip is dark in both modes) | oklch(0.2 0.025 280) #141521 | oklch(0.13 0.02 280) #06060f |
| `--tip-ink` | oklch(0.93 0.015 85) #ece7dd | same |
| `--tip-gold` | oklch(0.82 0.12 85) #e8be62 | same |
| `--r-common` | oklch(0.36 0 0) #3d3d3d | oklch(0.92 0 0) #e4e4e4 |
| `--r-uncommon` | oklch(0.5 0.14 150) #007834 | oklch(0.8 0.17 145) #6fda75 |
| `--r-rare` | oklch(0.42 0.16 260) #0a46a2 | oklch(0.68 0.15 250) #449df0 |
| `--r-epic` | oklch(0.5 0.2 320) #922ba8 | oklch(0.8 0.13 330) #ed9ee5 |
| `--r-legendary` | oklch(0.48 0.12 55) #8f4700 | oklch(0.82 0.14 70) #feb354 |

Inside the tooltip, rarity always uses the dark-mode values, because the tooltip background is dark in both modes.

**The drawn bottle** (story 2.10) is put together from shared parts: a shape, a stopper, a label and their colors. One line for each
brand in `resources/js/lib/bottles/` says which, and below it what differs on the bottles that don't look like the rest. To draw a new brand,
add its line. The brands' colors are written there, not as tokens, and are the same in light and dark. Only the thin edge around a
bottle differs, so a black cap shows on a dark slot. Small bottles have bars where a large one has words.

**On the Finished tab** (story 2.12) the same bottles are drawn as clear glass, `--bottle-empty`, the same in light and dark. The words say it too: "Finished May 2026". A person's own photo stays as it is.

**A brand without a line** gets the plain bottle, with its own `--bottle-*` colors in `resources/css/app.css`. The cap and label
bands show the style. With several styles, the first of these wins: bottled-in-bond, wheated, high-rye (and rye whiskey), cask strength, single
barrel, small batch, straight, bourbon. The styles are always written out on the bourbon page, so the color is only decoration.

**Blanton's stoppers** (story 2.9): in the details, eight riders stand on their letters. Found is solid gold on a solid base, missing is a dashed outline, so color is never the only sign. A full set stands on a drawn stave, `--stave`, the same in light and dark. The rider is "horse-human" from Material Design Icons (Apache License 2.0), never a copy of the real stoppers.

**Marks on a friend's bottle** (story 8.10): a bookmark on gold means it's on my wishlist, a tick on gray that I own it. The words are always near: a legend below a grid, the words themselves in a list, and in the slot's name for a screen reader (`bottle-mark.tsx`).

**Rarity display rule:** always the word plus 1–5 gem pips (◆), with the color on top as flavor. Rarity colors are never used as chart series; charts use `--primary` plus `--chart-context`.

---

### Screen sizes

Designed for the phone first; bigger screens get more room, never different features.

| Width | Layout | Item details | Navigation |
|---|---|---|---|
| Phone, under 640px | One column; stash grid 5 slots wide | Bottom sheet over the page | Bottom tab bar |
| Tablet, 640–1023px | One column, content up to 720px; grid 8 wide | Bottom sheet | Bottom tab bar |
| Desktop, 1024px and up | Sidebar, content and a docked details panel (like a character pane beside your bags); max width 1280px | Docked panel on the right. **Hovering** or focusing a slot previews it there. A click keeps it, with its buttons, until another click or Esc: passing other slots doesn't replace it | Left sidebar with labels |

The stash opens as a list. The Grid/List switch beside Sort is remembered on that device. Search results and the wishlist are always lists. In a list, the docked panel shows the facts without buttons, because the rows have them.

Desktop-only extras, all optional, since every action also works by click and touch:
- Hover previews follow WCAG 2.2 SC 1.4.13: they appear on focus too, stay while hovered, and close with Esc.
- Keyboard: arrow keys move between slots, Enter opens a bottle, Esc closes it.
- The Stats page shows its lists and charts two per row.
- A friend's stats (8.12) are four lists of bars with every number beside its bar, in text. So they need no table or summary line, unlike the charts on the Stats page.

Built with Tailwind's `sm` / `lg` breakpoints (640 / 1024). The `ux-reviewer` takes screenshots at 375px and 1280px (already in its brief).

## 5. Checks (run 2026-12-22)

**WCAG 2.2 contrast:** all 47 text and border pairs pass (text needs 4.5:1, borders and slot outlines need 3:1). The first run failed one pair: the light trim on a slot was 2.82:1. Trim was darkened to oklch(0.57 0.11 72), which gives 3.49:1. Lowest text pairs then: Legendary on the light panel at 4.85:1, and Uncommon on the light panel at 5.40:1. On the page itself (`--bg`), where a whiskey's name stands, Legendary was 4.37:1, too faint. It was darkened on 2026-12-31 to oklch(0.48 0.12 55): 5.89:1 there and 6.53:1 on the panel.

**Color-blind check (dataviz `validate_palette.js`, all pairs):**

| Set | Contrast vs surface | Normal-vision separation | Color-blind separation |
|---|---|---|---|
| Light rarity on parchment | PASS | PASS (worst ΔE 17.1) | **FAIL**: Epic vs Rare ΔE 1.3 (protan) |
| Rarity on dark tooltip | PASS | PASS (worst ΔE 17.1) | **FAIL**: Legendary vs Uncommon ΔE 5.5 (deutan) |

**What the failure means:** the genre's five rarity hues can't all be told apart under color blindness, whatever the exact shades. It also flags gray Common as "reads gray", which is intended. So principle 5 is not optional: rarity always shows its word and pip count, and color is never its only signal. Re-run the validator in Phase 1 when the tokens move into `resources/css`.

---

## 6. Words

**Voice:** a friend who knows bourbon and plays games. Warm, quick and a little playful in themed places; plain everywhere in section 2's Plain rows. Sentence case. No snobbery about price or proof.

| Use | Instead of |
|---|---|
| Stash: everything on the Stash page, so "in your stash". The addresses and the code still say `shelf` | Shelf, Inventory, Bags |
| Wishlist; "Add to wishlist"; "Found it" | Hunt log, Quest log, Quests |
| Rarity: Common, Uncommon, Rare, Epic, Legendary | (shown only with pips) |
| Your stats | Character sheet, Level, XP |
| "Paid" for what someone typed, "store price" for our estimate, always with "About"; "your own value" | Worth, market, resale; "value" alone |
| Sealed, Open, Finished | Killed, Emptied (killed is a search alias only) |
| Friends; "Add", "Requested", "Accept", "Decline" | Party, Guild, Followers |
| "Sam found Blanton's" (off the wishlist) | Loot, Drop |
| "You want", "New to you", "Both own" | In common, Match, Trade |
| Achievement (later) | Badge, Trophy |

**Never use:** Blizzard or WoW names, places, factions or terms (Azeroth, Horde, Alliance, soulbound, "binds when picked up", hearthstone, "/roll", gold as a currency); anything about how much or how fast you drink (chug, streak, kill count, "drink up"); "please", "successfully", "simply".

**Empty states**
- Stash: "Your stash is empty." / "Add the first bottle you own." / button *Add bottle*
- Wishlist: "Your wishlist is empty." / "Add a bourbon you're looking for and it'll wait here." / *Add to wishlist*
- Search, no match: "Nothing in your stash matches "blan"." / *Search the catalog*
- Friends: "No friends here yet." / "When you both say yes, you can look through each other's stash and see what they're looking for." / *Share your link* and *Search for a username*
- Friends feed: "Nothing new from your friends."
- Finished: "No finished bottles." / "When you finish a bottle, it moves here."
- Tasted: "Nothing here yet." / "Whiskeys you've tried without finishing a bottle go here." / *Rate a pour*
- Tastings: "No tastings yet." / "Rate a pour to start your notes." / *Rate a pour*
- Stats below the minimum: the story's own line, e.g. "Rate and price 5 bourbons to see whether price matches your taste."

**Errors (plain)**
- "That date's in the future. Pick today or earlier."
- "The finished date can't be before the opened date."
- "This browser can't open that file as a photo. Choose a JPEG or PNG."
- "Couldn't send your photo. Check your connection and try again."
- "Couldn't save the bottle. Check your connection and try again."
- "That email is already registered. Log in instead."
- "That username is taken. Try another."
- "Nobody here has that username."

**Toasts** (a colored bar at the side and no outline, so none looks like a search box: `lib/notice.ts`)
- "Added Weller Special Reserve to your stash." (a panel with *View my stash*, *Add another whiskey* and *Rate a pour*. It has a tick)
- "“Zinc Heron” is sent for review." (the same kind of panel. It asks "Do you have a bottle of it?", with *Yes, add my bottle* and *Not now*)
- "Weller Special Reserve opened" (with *Undo*)
- "Last bottle of Blanton's finished. It's under Finished now." (with *Undo*)
- "Found it. Blanton's moved to your stash." (from the wishlist)
- Later: "Achievement: Bonded — taste 10 bottled-in-bonds"

---

## 7. Homage, not copy: originality check

Things that could be traced to a specific game, and what we do instead:

| Risk | Status |
|---|---|
| Five-tier rarity with gray / green / blue / purple / orange | A genre convention used across many games (looter shooters, ARPGs, MMOs); our own shades and names, always paired with pips. Kept |
| Tooltip line order (name, type, stats, flavor quote) | A genre convention; our lines are real label facts. Kept |
| Gold-trimmed dark panels | A genre convention; no textures, art or frame artwork copied. Kept |
| Font | Cinzel (OFL, Google Fonts), not any game's licensed typeface |
| Icons | Our own simple bottle and gem icons (Tabler, MIT) |
| Words | Banned list above; "Stash" is ours; Wishlist is the plain word |
| Sounds, logos, screenshots, maps | None used |

Nothing on the list is a specific asset, typeface, term or exact layout from World of Warcraft.

---

## 8. Friend test (run with 3–5 bourbon drinkers, on a phone)

**5-second test:** open the prototype on the Stash, show it for 5 seconds, then hide it. Ask:
1. "What is this app for?"
2. "What do the colored borders mean?"
3. "What's one word for how it felt?"

**Fails if** most people can't say it tracks a bourbon collection, or most answer "price" or "how expensive" to question 2.

**Timed lookup:** say "You're in a store. Do you own Blanton's?" Start the timer when they get the phone, and stop it when they answer. Run it on the themed prototype and then on the plain version (the prototype's "Plain version" switch), alternating which goes first between people.

**Fails if** the themed version's median time is slower than the plain version's. (The correct answer is "No, it's on my wishlist".)

Write the results under this section with the date.
