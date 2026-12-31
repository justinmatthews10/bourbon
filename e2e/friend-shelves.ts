import type { Page } from '@playwright/test';

import { anotherPhone, befriend, signUpWithUsername, sql, userId } from './friends-support';

export interface OnShelf {
    state?: 'owned' | 'tasted' | 'wishlist';
    /** Sealed and open. Only for `owned`. */
    bottles?: [number, number];
    stars?: number;
    flavors?: string[];
}

/** Straight into the test database: a shelf with every kind of whiskey would take the pages minutes. */
export function putOnShelf(email: string, shelf: Record<string, OnShelf>) {
    for (const [whiskey, { state, bottles = [1, 0], stars, flavors = [] }] of Object.entries(shelf)) {
        const [sealed, open] = state === 'owned' ? bottles : [0, 0];
        sql(
            `create temp table about as
                select users.id as user_id, products.id as product_id from users, products
                where email = :'email' and products.name = :'whiskey' and products.status = 'approved';
            insert into shelf_entries (user_id, product_id, state, created_at, updated_at)
                select user_id, product_id, :'state', now(), now() from about where :'state' <> '';
            insert into bottles (user_id, product_id, status, created_at, updated_at)
                select user_id, product_id, 'sealed', now(), now() from about, generate_series(1, :sealed);
            insert into bottles (user_id, product_id, status, opened_on, created_at, updated_at)
                select user_id, product_id, 'open', '2026-05-01', now(), now() from about, generate_series(1, :open);
            with rated as (
                insert into tastings (user_id, product_id, tasted_on, stars, created_at, updated_at)
                select user_id, product_id, '2026-05-02', nullif(:'stars', '')::numeric, now(), now()
                from about where :'stars' <> '' returning id
            )
            insert into tasting_flavor_tags (tasting_id, flavor_tag_id)
                select rated.id, flavor_tags.id from rated, flavor_tags
                where name = any(string_to_array(:'flavors', ','));`,
            {
                email,
                whiskey,
                state: state ?? '',
                sealed: String(sealed),
                open: String(open),
                stars: stars === undefined ? '' : String(stars),
                flavors: flavors.join(','),
            },
        );
    }
}

/** Someone new on `page`, with a new friend called Robin. */
export async function withRobin(page: Page) {
    const me = await signUpWithUsername(page);
    const phone = await anotherPhone(page.context().browser()!);
    const robin = await signUpWithUsername(phone);
    await phone.context().close();
    sql("update users set name = 'Robin Ashdown' where email = :'email'", { email: robin.email });
    befriend(me.email, robin.email);

    return { me: me.email, robin: robin.email, address: `/friends/${userId(robin.email)}` };
}

export function share(email: string, stash: boolean, wishlist: boolean) {
    sql(
        "update users set shares_stash = :'stash'::boolean, shares_wishlist = :'wishlist'::boolean where email = :'email'",
        { email, stash: String(stash), wishlist: String(wishlist) },
    );
}

/** The same for each of them. */
export const each = (whiskeys: string[], shelf: OnShelf) =>
    Object.fromEntries(whiskeys.map((whiskey) => [whiskey, shelf]));

/** Enough for a full grid. Not the whiskeys of story-a-1-shelves, which counts who has them. */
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
