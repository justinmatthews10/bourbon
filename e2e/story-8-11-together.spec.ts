import { expect, test, type Locator, type Page } from '@playwright/test';

import { putOnShelf, share, withRobin } from './friend-shelves';
import { sql } from './friends-support';
import { collectConsoleErrors, expectAccessible, expectNoSidewaysScroll } from './support';

const list = (page: Page, id: string) => page.getByTestId(id);
const names = (card: Locator) => card.getByRole('link');

function fill(me: string, robin: string) {
    putOnShelf(robin, {
        'Marble Goose 12 Year': { state: 'owned', bottles: [1, 1], stars: 5 },
        'Sleepy Anvil Bonded': { state: 'owned', bottles: [0, 1] },
        'Paper Heron Single Barrel': { state: 'wishlist' },
        'Tin Rooster': { state: 'tasted', stars: 3.5 },
        'Ninth Fence': { state: 'owned', stars: 4 },
        'Fiddler’s Gap Four-Grain Harvest Celebration Reserve': { state: 'owned', stars: 4 },
        'Crooked Ladder Top Rung': { state: 'tasted', stars: 5 },
        'Salt Owl': { state: 'owned', stars: 4.5 },
        'Salt Owl High Rye': { state: 'tasted', stars: 4.5 },
        'Velvet Plough': { state: 'tasted', stars: 4 },
        'Velvet Plough Bonded': { state: 'tasted', stars: 4 },
        'Hollow Drum': { state: 'tasted', stars: 4 },
        'Marble Goose Wheated': { state: 'tasted', stars: 3.5 },
    });
    putOnShelf(me, {
        'Marble Goose 12 Year': { state: 'wishlist' },
        'Sleepy Anvil Bonded': { state: 'wishlist' },
        'Paper Heron Single Barrel': { state: 'owned', bottles: [2, 1] },
        'Tin Rooster': { state: 'tasted', stars: 4.5 },
        'Ninth Fence': { state: 'tasted', stars: 4 },
        'Fiddler’s Gap Four-Grain Harvest Celebration Reserve': { state: 'tasted', stars: 2 },
    });
}

test('story 8.11: what we have for each other, in four lists', async ({ page }) => {
    const errors = collectConsoleErrors(page);
    const { me, robin, address } = await withRobin(page);
    fill(me, robin);
    await page.goto(`${address}/stats`);
    await page.getByRole('link', { name: 'You and Robin', exact: true }).click();
    await expect(page).toHaveURL(new RegExp(`${address}/together$`));
    await expect(page.getByRole('heading', { level: 2 })).toHaveText([
        'Robin has, you want',
        'You have, Robin wants',
        'You both rated',
        'Robin’s favorites, new to you',
    ]);

    await expect(names(list(page, 'you-want'))).toHaveText(['Marble Goose 12 Year', 'Sleepy Anvil Bonded']);
    const rows = page.getByTestId('you-want-row');
    await expect(rows.first()).toContainText('1 sealed · 1 open');
    await expect(rows.first()).toContainText('5 of 5 stars');
    await expect(rows.last()).toContainText('1 open');
    await expect(rows.last()).not.toContainText('stars');
    await expect(page.getByTestId('they-want-row')).toContainText('Yours: 2 sealed · 1 open');

    const both = list(page, 'both-rated');
    await expect(both.getByRole('columnheader')).toHaveText(['Whiskey', 'You', 'Robin']);
    await expect(names(both)).toHaveText([
        'Fiddler’s Gap Four-Grain Harvest Celebration Reserve',
        'Tin Rooster',
        'Ninth Fence',
    ]);
    await expect(both.getByRole('row').nth(2).getByRole('cell')).toHaveText([/4\.5 of 5 stars/, /3\.5 of 5 stars/]);

    await expect(names(list(page, 'favorites'))).toHaveText([
        'Crooked Ladder Top Rung',
        'Salt Owl',
        'Salt Owl High Rye',
        'Hollow Drum',
        'Velvet Plough',
    ]);
    await expect(list(page, 'favorites').getByTestId('more')).toHaveText('And 1 more.');
    await expect(page.getByTestId('kept-private')).toHaveCount(0);

    for (const target of [...(await names(page.getByRole('main')).all()), ...(await wishes(page).all())])
        expect((await target.boundingBox())!.height).toBeGreaterThanOrEqual(44);
    for (const colorScheme of ['light', 'dark'] as const) {
        await page.emulateMedia({ colorScheme });
        await expectAccessible(page, errors);
    }
    await page.setViewportSize({ width: 320, height: 640 });
    await expectNoSidewaysScroll(page);
});

const wishes = (page: Page) => page.getByTestId('add-to-wishlist');

test('story 8.11: adding a favorite to the wishlist stays here, in the same place', async ({ page }) => {
    const { me, robin, address } = await withRobin(page);
    fill(me, robin);
    await page.goto(`${address}/together`);
    const add = page.getByRole('button', { name: 'Add to your wishlist: Salt Owl', exact: true });
    await add.scrollIntoViewIfNeeded();
    const before = await page.evaluate(() => window.scrollY);
    await add.focus();
    await page.keyboard.press('Enter');

    // It takes focus, so it's read out and the keyboard isn't lost with the button.
    await expect(page.getByTestId('status')).toHaveText('Salt Owl is on your wishlist.');
    await expect(page.getByTestId('status')).toBeFocused();
    await expect(page).toHaveURL(new RegExp(`${address}/together$`));
    await expect(names(list(page, 'you-want'))).toHaveText(['Marble Goose 12 Year', 'Salt Owl', 'Sleepy Anvil Bonded']);
    // The next one takes its place.
    await expect(names(list(page, 'favorites'))).toHaveText([
        'Crooked Ladder Top Rung',
        'Salt Owl High Rye',
        'Hollow Drum',
        'Velvet Plough',
        'Velvet Plough Bonded',
    ]);
    await expect(page.getByTestId('more')).toHaveCount(0);
    // The browser keeps what's on the screen in its place while a list above it grows by one row.
    const moved = (await page.evaluate(() => window.scrollY)) - before;
    expect(moved).toBeGreaterThanOrEqual(0);
    expect(moved).toBeLessThan(200);

    expect(
        sql(
            `select state from shelf_entries join users on users.id = user_id join products on products.id = product_id
            where email = :'me' and products.name = 'Salt Owl'`,
            { me },
        ),
    ).toBe('wishlist');
});

test('story 8.11: lists that need something private are gone, and one line says what', async ({ page }) => {
    const errors = collectConsoleErrors(page);
    const { me, robin, address } = await withRobin(page);
    fill(me, robin);
    const headings = page.getByRole('heading', { level: 2 });
    const line = page.getByTestId('kept-private');

    share(robin, false, true);
    await page.goto(`${address}/together`);
    await expect(line).toHaveText('Robin keeps their stash private.');
    await expect(headings).toHaveText(['You have, Robin wants']);
    await expectAccessible(page, errors);

    share(robin, true, false);
    await page.reload();
    await expect(line).toHaveText('Robin keeps their wishlist private.');
    await expect(headings).toHaveText(['Robin has, you want', 'You both rated', 'Robin’s favorites, new to you']);

    share(robin, false, false);
    await page.reload();
    await expect(line).toHaveText('Robin keeps their stash and wishlist private.');
    await expect(headings).toHaveCount(0);
});

test('story 8.11: with nothing on either shelf each list says so', async ({ page }) => {
    const errors = collectConsoleErrors(page);
    const { address } = await withRobin(page);
    await page.goto(`${address}/together`);
    await expect(page.getByTestId('empty')).toHaveText([
        'Robin has nothing from your wishlist right now.',
        'You have nothing from Robin’s wishlist right now.',
        'There’s no whiskey you both rated yet.',
        'Nothing Robin gave 4 stars or more is new to you right now.',
    ]);
    await expectAccessible(page, errors);
});
