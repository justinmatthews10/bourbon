# Infinity bottle: plan for later

Kept by the user as a future idea on 2026-12-31. Not scheduled or built, and it has no story number yet. Rough size: medium.

An infinity bottle is a blend you keep topping up, often with the last ounces of other bottles.

## What people do
1. Start one and name it, such as "House blend". They can have several.
2. Add a whiskey: pick it from the stash or the catalog, and say how many ounces went in.
3. From the second addition on, say roughly how much was left before pouring. The app suggests the full amount, for when nobody has had any.
4. See the proof, what share each whiskey has, and the log of additions.

Finishing a bottle offers "Add the last of it to an infinity bottle". It's one tap to skip.

## The math
- What was left keeps its mix, so every share shrinks alike. The proof is the average of the proofs, weighted by ounces.
- Example: 3 oz at 90 proof and 2 oz at 120 make 102 proof. With 3 oz left, adding 3 oz at 100 gives 101 proof: 30% of the first, 20% of the second and 50% of the third.
- Alcohol and water shrink slightly when mixed. A rough check of four blends put the simple average at most 0.4 proof too low, so the app says "About 101 proof".
- The proof is a release's own when it has one, and can be typed in for a barrel pick. It's saved with the addition, so a later change in the catalog doesn't rewrite the log.
- An addition without a proof makes the total "not known", with the name of the whiskey that needs one.

## Rules
- It's the one place that tracks how much is left. Normal bottles still don't (`decisions.md` B and I).
- Private to its owner, friends included, because the log shows how fast it goes (`design.md` principle 4). No reminders to top it up or drink it.
- It isn't in Stats or the store price total, and it isn't a whiskey in the catalog.
- Additions can be fixed or removed, and everything after them is worked out again.
- Removing a bottle from the stash keeps the addition. Merging whiskeys moves it to the kept one. Deleting the account deletes it all.

## In the code
- Two tables: `infinity_bottles` (owner, name, started on) and `infinity_additions` (infinity bottle, whiskey, release, proof, amount, amount left before, date). Amounts are stored in ml and shown in ounces.
- The blend is worked out from the log each time, in one place on the server. Nothing worked out is stored.
- Pages: a link from Stash, a page per infinity bottle, and the offer when a bottle is finished.
- The export gets a list `infinity_bottles`. Adding it keeps version 1.

## Done when
- The example above gives 102, then 101 proof, with 30%, 20% and 50%.
- Changing the first addition changes every later proof and share.
- "Left before" can't be more than what was in it.
- Another person, friends included, gets a 404.

## Left out for now
Rating the blend, sharing the recipe with friends, and trying a blend before pouring it.
