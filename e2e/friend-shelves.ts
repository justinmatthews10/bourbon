import { sql } from './friends-support';

/**
 * Puts whiskeys on someone's shelf without the pages for it, as they'd be after adding a sealed bottle, rating one or
 * choosing Wishlist. The last one is the newest. Each is a name, and the stars for one that's rated.
 */
export function shelve(email: string, state: 'owned' | 'tasted' | 'wishlist', whiskeys: (string | [string, number])[]) {
    for (const whiskey of whiskeys) {
        const [name, stars] = typeof whiskey === 'string' ? [whiskey, null] : whiskey;
        const values = { email, state, name };
        const from = `from users, products where users.email = :'email' and products.name = :'name' and products.status = 'approved'`;
        sql(
            `insert into shelf_entries (user_id, product_id, state, state_before_bottles, created_at, updated_at)
            select users.id, products.id, :'state', case when :'state' = 'owned' then 'off_shelf' end, now(), now() ${from}`,
            values,
        );
        if (state === 'owned') {
            sql(
                `insert into bottles (user_id, product_id, status, created_at, updated_at)
                select users.id, products.id, 'sealed', now(), now() ${from}`,
                values,
            );
        }
        if (stars !== null) {
            sql(
                `insert into tastings (user_id, product_id, tasted_on, stars, created_at, updated_at)
                select users.id, products.id, '2026-05-01', :'stars', now(), now() ${from}`,
                { ...values, stars: String(stars) },
            );
        }
    }
}

/** Approved whiskeys of the seeders. Not those of story-a-1-shelves, which counts who has them. */
export const SOME = [
    'Paper Heron',
    'Paper Heron Small Batch',
    'Paper Heron Single Barrel',
    'Paper Heron Barrel Proof',
    'Sleepy Anvil',
    'Sleepy Anvil Bonded',
    'Sleepy Anvil High Rye',
    'Sleepy Anvil Night Shift',
    'Marble Goose Wheated',
    'Marble Goose 12 Year',
    'Crooked Ladder Top Rung',
    'Ninth Fence Bottled in Bond',
    'Crooked Ladder Rung No. 7',
    'Velvet Plough Bonded',
];
