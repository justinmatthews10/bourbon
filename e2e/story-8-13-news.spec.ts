import { expect, test, type Page } from '@playwright/test';

import { anotherPhone, befriend, signUpWithUsername, sql, userId } from './friends-support';
import {
    addBottles,
    collectConsoleErrors,
    expectAccessible,
    expectNoSidewaysScroll,
    openBourbon,
    rate,
} from './support';

const lines = (page: Page) => page.getByTestId('feed-line');
const line = (page: Page, whiskey: string) =>
    lines(page).filter({ has: page.getByRole('link', { name: whiskey, exact: true }) });

/** Puts whiskeys on someone's shelf without the pages for it. */
const shelve = (email: string, state: string, names: string[]) =>
    sql(
        `insert into shelf_entries (user_id, product_id, state, created_at, updated_at)
        select :'id', id, :'state', now() - interval '3 days', now() from products
        where name = any(string_to_array(:'names', '|'))`,
        { id: userId(email), state, names: names.join('|') },
    );

/** Every link and button of the news that shows. */
async function expectRoomToTap(page: Page) {
    for (const target of await page.getByTestId('feed').locator('a:visible, summary:visible').all()) {
        const { height } = (await target.boundingBox())!;
        expect(height, await target.innerText()).toBeGreaterThanOrEqual(44);
    }
}

test('story 8.13: a day of a friend is a few lines, with stars and what I have of it', async ({ page, browser }) => {
    const errors = collectConsoleErrors(page);
    const me = await signUpWithUsername(page);
    const other = await anotherPhone(browser);
    const friend = await signUpWithUsername(other);
    befriend(friend.email, me.email);
    sql("update users set name = 'Robin Ashdown' where email = :'email'", { email: friend.email });
    shelve(me.email, 'wishlist', ['Sleepy Anvil Bonded', 'Paper Heron']);
    shelve(me.email, 'owned', ['Crooked Ladder Top Rung']);
    shelve(friend.email, 'wishlist', ['Sleepy Anvil Bonded']);

    // Found and rated the same day: one line.
    await openBourbon(other, 'Sleepy Anvil Bonded');
    await addBottles(other);
    await rate(other, 4.5);
    for (const name of ['Paper Heron', 'Crooked Ladder Top Rung', 'Salt Owl High Rye']) {
        await openBourbon(other, name);
        await addBottles(other, 2);
    }

    await page.goto('/friends/news');
    await expect(page.getByRole('heading', { level: 1, name: 'News' })).toBeVisible();
    await expect(lines(page)).toHaveCount(2);
    const found = line(page, 'Sleepy Anvil Bonded');
    await expect(found).toContainText('Robin found · Today');
    await expect(found).toContainText('4.5 of 5 stars');
    await expect(found).toContainText('On your wishlist');
    await expect(found.locator('svg[viewBox="0 0 120 200"], [data-testid^=bottle]').first()).toBeVisible();
    await expect(found.getByRole('link', { name: 'Robin Ashdown' })).toHaveAttribute(
        'href',
        `/friends/${userId(friend.email)}`,
    );

    const added = lines(page).filter({ hasText: 'Robin added 3 whiskeys · Today' });
    await expect(added).toContainText('1 on your wishlist');
    await expect(added).toContainText('You own 1');
    await expectRoomToTap(page);

    // By keyboard: from the friend's name to the line that opens, and on to what's in it.
    const heron = added.getByRole('link', { name: 'Paper Heron' });
    await expect(heron).toBeHidden();
    await added.locator('summary', { hasText: 'Show the 3 whiskeys' }).focus();
    await page.keyboard.press('Space');
    await expect(heron).toBeVisible();
    await expect(added.getByText('Hide the 3 whiskeys')).toBeVisible();
    const inIt = added.getByRole('listitem');
    await expect(inIt).toHaveCount(3);
    await expect(inIt.filter({ hasText: 'Crooked Ladder' })).toContainText('You own it');
    await expect(inIt.filter({ hasText: 'Paper Heron' })).toContainText('On your wishlist');
    await expect(inIt.filter({ hasText: 'Salt Owl' })).not.toContainText(/your wishlist|own/);
    await expectRoomToTap(page);

    for (const colorScheme of ['light', 'dark'] as const) {
        await page.emulateMedia({ colorScheme });
        await expectAccessible(page, errors);
    }
    // Names without a space to break at.
    sql("update users set name = 'Robinwithaverylongnamewithoutanyspaceinit' where email = :'email'", {
        email: friend.email,
    });
    await page.setViewportSize({ width: 320, height: 640 });
    await page.reload();
    await expectNoSidewaysScroll(page);
    await other.context().close();
});

test('story 8.13: what is undone leaves its line, and the last one takes it away', async ({ page, browser }) => {
    const me = await signUpWithUsername(page);
    const other = await anotherPhone(browser);
    const friend = await signUpWithUsername(other);
    befriend(friend.email, me.email);
    await openBourbon(other, 'Salt Owl High Rye');
    await addBottles(other);
    await openBourbon(other, 'Paper Heron');
    await addBottles(other);

    await page.goto('/friends/news');
    await expect(lines(page)).toHaveCount(1);
    await expect(lines(page)).toContainText('added 2 whiskeys');

    await other.getByRole('link', { name: /^Change or remove/ }).click();
    await other.getByTestId('remove-bottle').click();
    await other.getByTestId('remove-bottle-confirm').click();
    await expect(other.getByTestId('status')).toContainText('The bottle is removed');
    await page.reload();
    await expect(line(page, 'Salt Owl High Rye')).toContainText('Sam added · Today');
    await expect(lines(page)).toHaveCount(1);
    await expect(page.getByText('Paper Heron')).toHaveCount(0);

    sql("update users set shares_stash = false where email = :'email'", { email: friend.email });
    await page.reload();
    await expect(page.getByTestId('feed')).toContainText('Nothing new from your friends.');
    await other.context().close();
});

test('story 8.13: Friends shows the first lines too, and opening it clears the dot', async ({ page, browser }) => {
    const me = await signUpWithUsername(page);
    const other = await anotherPhone(browser);
    const friend = await signUpWithUsername(other);
    befriend(friend.email, me.email);
    await openBourbon(other, 'Paper Heron');
    await addBottles(other);

    const dot = page.getByTestId('friends-dot');
    await page.goto('/catalog');
    await expect(dot.first()).toBeAttached();
    await page.goto('/friends');
    await expect(line(page, 'Paper Heron')).toContainText('Sam added · Today');
    await expect(dot).toHaveCount(0);
    await page.goto('/catalog');
    await expect(dot).toHaveCount(0);
    await other.context().close();
});

test.describe('in New York', () => {
    test.use({ timezoneId: 'America/New_York' });

    test('story 8.13: a day in the news is a day where the person is', async ({ page, browser }) => {
        const me = await signUpWithUsername(page);
        const other = await anotherPhone(browser);
        const friend = await signUpWithUsername(other);
        befriend(friend.email, me.email);
        shelve(friend.email, 'wishlist', ['Paper Heron', 'Salt Owl High Rye']);
        // One minute before and after midnight there, whatever the time is now.
        for (const [whiskey, minutes] of [
            ['Paper Heron', -1],
            ['Salt Owl High Rye', 1],
        ] as const) {
            sql(
                `update shelf_entries set created_at = (date_trunc('day', now() at time zone 'America/New_York')
                    + :'minutes'::int * interval '1 minute') at time zone 'America/New_York'
                where user_id = :'id' and product_id = (select id from products where name = :'whiskey')`,
                { id: userId(friend.email), minutes: String(minutes), whiskey },
            );
        }

        for (const path of ['/friends/news', '/friends']) {
            await page.goto(path);
            await expect(line(page, 'Salt Owl High Rye')).toContainText('is looking for · Today');
            await expect(line(page, 'Paper Heron')).toContainText('is looking for · Yesterday');
        }
        await other.context().close();
    });
});
