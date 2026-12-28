# Catalog drafts

One bourbon per `.json` file, named after it: `weller-special-reserve.json`. Don't rename a file once it's imported: the
name is how the importer knows it has seen it. What belongs in an entry: [`docs/product/catalog.md`](../../../docs/product/catalog.md).

```bash
cargo run -- catalog:import
```

Each good file becomes a draft for an admin to review. Files with problems are listed and left out, and the command exits
with 1. It's safe to run again: files already imported are skipped, and later edits to them are reported, not applied.

To approve drafts the owner already said yes to, without opening each one, list them with their availability in
[`../catalog-approved.json`](../catalog-approved.json) and run:

```bash
cargo run -- catalog:approve
```

It leaves alone anything an admin changed or decided since the import, and refuses an entry that breaks a label rule. The
first 50 were approved by the owner on 2026-12-27, and the other whiskeys later the same day.

```json
{
    "name": "Copper Lantern Bonded",
    "brand": "Copper Lantern",
    "distillery": "Made-Up Hollow Distillery",
    "styles": ["straight_bourbon", "bottled_in_bond", "high_rye"],
    "proof": 100,
    "age": 4,
    "mashbill": { "corn": 60, "rye": 28, "wheat": 0, "barley": 12 },
    "price_range": "$$",
    "description": "Two or three sentences in our own words.",
    "aliases": ["Copper Lantern BiB"],
    "releases": [{ "kind": "pick", "label": "Corner Shop Barrel 7", "proof": 100 }],
    "sources": ["https://copper-lantern.example/bonded"]
}
```

| Field | What to write |
|---|---|
| `name`, `brand`, `distillery` | Text. For sourced bourbon: `"sourced (MGP)"` |
| `styles` | One or more of `bourbon`, `straight_bourbon`, `bottled_in_bond`, `wheated`, `high_rye`, `small_batch`, `single_barrel`, `cask_strength`. For anything but bourbon, also `rye_whiskey`, `straight_rye`, `tennessee`, `wheat_whiskey`, `american_single_malt`, `american_whiskey`, `scotch_single_malt`, `scotch_blended`, `irish`, `canadian`, `japanese`, `world_whisky` |
| `proof` | A number, at most 2 decimal places |
| `age` | Whole years, or `"NAS"` for no age statement |
| `mashbill` | All four grains as whole percentages, 100 or less in total, or `"undisclosed"` |
| `price_range` | `$` under $35, `$$` to $57.99, `$$$` to $100, `$$$$` above |
| `description` | One paragraph, never copied from a producer or a store |
| `aliases` | Optional. Other names people search for |
| `releases` | Optional. `kind` is `batch`, `year` or `pick`. `proof` only when it differs from the product's |
| `sources` | The web pages used: the producer's own page, the TTB label record, or a state price list |

There's no `availability` (the admin sets it on approval) and no image (each needs its own license record). Any other
field is reported as a mistake. The label rules, such as bottled-in-bond being exactly 100 proof, are checked too.
