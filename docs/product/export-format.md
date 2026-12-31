# The export file

What `Profile → Download your data` (JSON) and `GET /api/me/export` give, story 6.1. The future recommendation tool reads
this shape. Code: `src/export/mod.rs`. **Version 1.** Adding a field keeps the version. Renaming, removing or changing the
meaning of one raises it.

```json
{
    "format": "bourbon-export",
    "version": 1,
    "exported_at": "2026-12-27T18:00:00Z",
    "bourbons": [
        {
            "id": 12,
            "name": "Copper Lantern Bonded",
            "brand": "Copper Lantern",
            "distillery": "Copper Lantern",
            "styles": ["straight_bourbon", "bottled_in_bond"],
            "proof": 100.0,
            "age_years": 4,
            "mashbill": { "corn": 75, "rye": 13, "wheat": null, "barley": 12 },
            "price_range": "$$",
            "rarity": "uncommon",
            "shelf": "owned",
            "on_shelf_since": "2026-11-02T17:20:00Z",
            "bottles": [
                {
                    "status": "open",
                    "release": { "kind": "batch", "label": "Batch 7", "proof": 101.5 },
                    "price": 49.99,
                    "store": "Corner Spirits",
                    "purchased_on": "2026-11-01",
                    "size_ml": 750,
                    "opened_on": "2026-11-20",
                    "finished_on": null,
                    "stopper_letter": null,
                    "own_value": 65.0
                }
            ],
            "ratings": [
                {
                    "tasted_on": "2026-11-20",
                    "stars": 4.5,
                    "release": null,
                    "nose": "Toffee",
                    "palate": null,
                    "finish": null,
                    "flavors": ["Caramel", "Oak"]
                }
            ]
        }
    ]
}
```

- `null` means not known or not filled in. A price of `0` is a gift.
- `shelf`: `owned`, `tasted`, `wishlist`, or `null` when only ratings are left.
- `status`: `sealed`, `open`, `finished`. `release.kind`: `batch`, `year`, `pick`.
- `stopper_letter`: the letter on a Blanton's stopper, `B`, `L`, `A`, `N`, `T`, `O`, `N:` or `S`. `N:` is the second N, which
  has a colon on the stopper too.
- `own_value`: what the person says the bottle counts for in their stats, in place of its store price. `null` means they
  didn't say. Store prices themselves are the app's estimates, so they aren't in the file.
- `rarity`: `common`, `uncommon`, `rare`, `epic`, `legendary`.
- `release.proof` is `null` when nobody entered one for the release. Then the bourbon's own applies.
- Bourbons are by name, bottles by when they were added, ratings from oldest to newest.
- **Left out:** name, email, date of birth, photos, and bourbons the person only suggested. One they
  suggested and also added or rated is in the file. So the file can go to another tool
  without saying whose it is, except for what someone wrote in their notes or store names.

The CSV files are tables of the same data: `stash.csv`, `bottles.csv` and `ratings.csv`. Some details are only in the JSON,
such as styles, mashbill, price range, and the kind and proof of a release. `Added on (UTC)` can be a day later than
where the person lives. `Bottles left` counts sealed and open ones. A cell that a spreadsheet would run
as a formula gets a `'` in front.

## With a phone app
`POST /api/login` with `{"email", "password"}` gives `{"token", "expires_at"}`. Send it as `Authorization: Bearer <token>`.
It works for 90 days, or until the password changes, or until `DELETE /api/login`.
