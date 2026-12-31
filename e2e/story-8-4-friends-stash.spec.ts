import { expect, test, type Page } from '@playwright/test';

import {
    anotherPhone,
    befriend,
    demoFriends,
    logInWithFriends,
    signUpWithUsername,
    sql,
    userId,
} from './friends-support';
import {
    addBottles,
    collectConsoleErrors,
    expectAccessible,
    expectNoSidewaysScroll,
    openBourbon,
    rate,
} from './support';

const MOTH = 'Lantern Moth Barrel Proof';
const PHONE = { width: 375, height: 812 };
const DESKTOP = { width: 1280, height: 800 };

const names = (page: Page) => page.getByTestId('shelf-row').getByRole('link');
const slot = (page: Page, name: string) => page.getByRole('button', { name: new RegExp(`^${name},`) });
const view = (page: Page, name: 'Grid' | 'List') => page.getByRole('button', { name, exact: true });
const tabs = (page: Page) => page.getByRole('navigation', { name: /’s stash$/ });
const tab = (page: Page, name: string) => tabs(page).getByRole('link', { name: new RegExp(`^${name}`) });
const chips = (page: Page) => page.locator('[data-testid^=chip-]');
const bothOwn = (page: Page) => page.getByRole('button', { name: /^Both own \d+$/ });
const main = (page: Page) => page.getByRole('main');

const openFriend = (page: Page, email: string, asked = '') => page.goto(`/friends/${userId(email)}${asked}`);

/** Someone new on `page`, and their friend, who's logged in elsewhere. */
async function twoFriends(page: Page) {
    const me = await signUpWithUsername(page);
    const other = await anotherPhone(page.context().browser()!);
    const friend = await signUpWithUsername(other);
    befriend(me.email, friend.email);

    return { friend, other };
}

test('story 8.4: a friend shows what they have, and none of it can be changed', async ({ page }) => {
    const errors = collectConsoleErrors(page);
    const changes: string[] = [];
    page.on('request', (request) => {
        if (request.method() !== 'GET') changes.push(`${request.method()} ${request.url()}`);
    });
    await page.setViewportSize(PHONE);
    await logInWithFriends(page);
    changes.length = 0;
    await openFriend(page, demoFriends.robin);

    await expect(page.getByRole('heading', { level: 1 })).toHaveText('Robin Ashdown');
    await expect(main(page)).toContainText('@robin_pours');
    await expect(page.getByTestId('friend-line')).toHaveText('@robin_pours · 1 owned · 1 tasted');
    await expect(page.getByTestId('kept-private')).toHaveCount(0);

    const row = page.getByTestId('shelf-row');
    await expect(row).toContainText('1 sealed · 1 open');
    await expect(row.getByTestId('my-rating')).toHaveText('Robin 5 of 5 stars');
    await expect(row.getByTestId('your-rating')).toHaveText('You 4.5 of 5 stars');
    await expect(row.getByTestId('your-side')).toHaveText('You own it');

    // The menu asks before it changes anything. Its own test is story-8-3-remove-and-block.
    const harmless = /^(Filters|You want|New to you|Both own|Grid|List|Close)|, Epic, Owned|^More about Robin Ashdown$/;
    const expectNothingToChange = async () => {
        const buttons = main(page).getByRole('button');
        for (const label of await buttons.evaluateAll((all) => all.map((one) => one.ariaLabel ?? one.textContent)))
            expect(label).toMatch(harmless);
        await expect(main(page).getByRole('link', { name: /Add|Found it|Tasted:|Rate/ })).toHaveCount(0);
    };
    await expectNothingToChange();

    await view(page, 'Grid').click();
    await slot(page, MOTH).click();
    const sheet = page.getByTestId('details-sheet');
    await expect(sheet.getByTestId('details-shelf')).toHaveText('Robin: 1 sealed · 1 open');
    await expect(sheet).toContainText('5 of 5 stars');
    await expect(sheet.getByTestId('friend-flavors')).toHaveText('Caramel, Oak');
    await expect(sheet.getByTestId('friend-note')).toContainText('Warm caramel and a new saddle.');
    await expect(sheet.getByTestId('your-side')).toContainText('You: owned');
    await expect(sheet.getByRole('button')).toHaveText(['Close']);
    await expectNothingToChange();
    await sheet.getByRole('button', { name: 'Close' }).click();

    // Its only bottle is finished: to friends that's just Tasted.
    await tab(page, 'Tasted').click();
    // A press that starts on the old tab and ends on the new one hits no button.
    await expect(tab(page, 'Tasted')).toHaveAttribute('aria-current', 'page');
    await view(page, 'List').click();
    await expect(names(page)).toHaveText(['Paper Heron']);
    await expect(page.getByTestId('bottle-counts')).toHaveCount(0);
    await expect(main(page)).not.toContainText(/finished/i);
    await expectNothingToChange();

    await tab(page, 'Wishlist').click();
    await expect(names(page)).toHaveText(['Crooked Ladder Top Rung']);
    await expect(chips(page)).toHaveCount(0);
    await expectNothingToChange();

    await page.getByRole('searchbox', { name: 'Search Robin’s stash' }).fill('crooked');
    await expect(page.getByTestId('shelf-result')).toContainText('On their wishlist');
    await expectNothingToChange();
    expect(changes).toEqual([]);
    expect(errors).toEqual([]);
});

test('story 8.4: what a friend keeps private is gone, and the page says so', async ({ page }) => {
    await logInWithFriends(page);
    await openFriend(page, demoFriends.lee, '?tab=owned&rating=5');
    await expect(page.getByTestId('kept-private')).toHaveText('Lee keeps their stash private.');
    await expect(page.getByTestId('friend-line')).toHaveText('@lee_farrow · 1 on their wishlist');
    // With one thing to see there's nothing to choose.
    await expect(tabs(page)).toHaveCount(0);
    await expect(page.getByRole('heading', { level: 2 })).toHaveText('Lee is looking for');
    await expect(names(page)).toHaveText([MOTH]);
    await expect(chips(page)).toHaveCount(0);
    await expect(main(page)).not.toContainText(/rating|rated|Lee \d/i);
    await expect(page.getByLabel('Sort', { exact: true }).locator('option')).toHaveText([
        'Recently added',
        'Name A–Z',
        'Rarity',
        'Proof',
    ]);
    await page.getByRole('button', { name: 'Filters' }).click();
    await expect(page.getByRole('group', { name: 'Filters' }).getByRole('combobox')).toHaveCount(2);
    await page.getByRole('searchbox').fill('moth');
    await expect(page.getByTestId('shelf-result')).toHaveCount(1);
    await expect(main(page)).not.toContainText(/rating|rated|Lee \d/i);
});

test('story 8.4: a switch turned off while someone looks counts at their next tap', async ({ page }) => {
    const { friend } = await twoFriends(page);
    await openFriend(page, friend.email);
    await expect(page.getByTestId('shelf-empty')).toHaveText('No bottles here yet.');
    sql("update users set shares_stash = false, shares_wishlist = false where email = :'email'", {
        email: friend.email,
    });
    await tab(page, 'Tasted').click();
    await expect(page.getByTestId('kept-private')).toHaveText('Sam keeps their stash and wishlist private.');
    await expect(tabs(page)).toHaveCount(0);
    await expect(page.getByTestId('shelf-empty')).toHaveCount(0);
    await expect(page.getByRole('searchbox')).toHaveCount(0);
});

test('story 8.4: my sort, the filters and chips work together on a friend', async ({ page }) => {
    test.slow();
    const { friend, other } = await twoFriends(page);
    for (const [name, stars] of [
        ['Velvet Plough', 3],
        ['Ninth Fence', 5],
        ['Tin Rooster Full Crow', 4],
    ] as const) {
        await openBourbon(other, name);
        await addBottles(other);
        await rate(other, stars);
    }
    await openBourbon(page, 'Velvet Plough');
    await addBottles(page);
    await rate(page, 2);
    await openBourbon(page, 'Tin Rooster Full Crow');
    await addBottles(page);

    await openFriend(page, friend.email);
    await expect(names(page)).toHaveText(['Tin Rooster Full Crow', 'Ninth Fence', 'Velvet Plough']);
    const sort = page.getByLabel('Sort', { exact: true });
    await sort.selectOption({ label: 'Their rating' });
    await expect(names(page)).toHaveText(['Ninth Fence', 'Tin Rooster Full Crow', 'Velvet Plough']);
    await expect(page).toHaveURL(/\/friends\/\d+$/);

    await expect(bothOwn(page)).toHaveText('Both own 2');
    await bothOwn(page).click();
    await expect(names(page)).toHaveText(['Tin Rooster Full Crow', 'Velvet Plough']);
    await expect(bothOwn(page)).toHaveAttribute('aria-pressed', 'true');
    await expect(page.getByTestId('match-count')).toHaveText('2 whiskeys match: Both own');
    const plough = page.getByTestId('shelf-row').filter({ hasText: 'Velvet Plough' });
    await expect(plough.getByTestId('my-rating')).toHaveText('Sam 3 of 5 stars');
    await expect(plough.getByTestId('your-rating')).toHaveText('You 2 of 5 stars');

    // A new order keeps the filter, and a filter keeps the order.
    await sort.selectOption({ label: 'Name A–Z' });
    await expect(page).toHaveURL(/\/friends\/\d+\?compare=both$/);
    await expect(names(page)).toHaveText(['Tin Rooster Full Crow', 'Velvet Plough']);
    await page.getByRole('button', { name: /^Filters/ }).click();
    await page.getByLabel('Their latest rating').selectOption('4');
    await expect(names(page)).toHaveText(['Tin Rooster Full Crow']);
    await page.getByRole('searchbox').fill('plough');
    await expect(page.getByTestId('no-results')).toBeVisible();
    await page.getByRole('link', { name: 'Search without filters' }).click();
    await expect(page.getByTestId('shelf-result')).toHaveCount(1);
    await expect(page).toHaveURL(/\/friends\/\d+\?q=plough$/);

    // The order is mine, so it counts at home too, and theirs is as it was.
    await page.goto('/shelf');
    await expect(sort).toHaveValue('name');
    await other.goto('/shelf');
    await expect(other.getByLabel('Sort', { exact: true })).toHaveValue('recently_added');
});

test('story 8.4: two quick choices on a friend both count', async ({ page }) => {
    await twoFriends(page).then(async ({ friend, other }) => {
        await openBourbon(other, 'Ninth Fence');
        await addBottles(other);
        await openFriend(page, friend.email);
    });
    // The first answer is still on its way when the second choice is made.
    const { promise: secondChoice, resolve: chosen } = Promise.withResolvers<void>();
    await page.route('**/sort', async (route) => {
        await secondChoice;
        await route.continue().catch(() => {});
    });
    await page.getByLabel('Sort', { exact: true }).selectOption({ label: 'Proof' });
    await bothOwn(page).click();
    chosen();
    await expect(page).toHaveURL(/\/friends\/\d+\?compare=both$/);
    await expect(page.getByTestId('none-left')).toBeVisible();
    await page.getByRole('link', { name: 'Clear filters' }).click();
    await expect(page.getByLabel('Sort', { exact: true })).toHaveValue('proof');
});

for (const colorScheme of ['light', 'dark'] as const) {
    test(`story 8.4: accessible in ${colorScheme}, and fits every screen`, async ({ page }) => {
        const errors = collectConsoleErrors(page);
        await page.emulateMedia({ colorScheme });
        await logInWithFriends(page);
        for (const size of [{ width: 320, height: 640 }, PHONE, DESKTOP]) {
            await page.setViewportSize(size);
            for (const asked of ['', '?tab=wishlist', '?q=o']) {
                await openFriend(page, demoFriends.robin, asked);
                await expect(page.getByRole('heading', { level: 1 })).toBeVisible();
                await expectNoSidewaysScroll(page);
                await expectAccessible(page, errors);
            }
            await openFriend(page, demoFriends.robin);
            await view(page, 'Grid').click();
            await slot(page, MOTH).click();
            const details = page.getByTestId(size === DESKTOP ? 'details' : 'details-sheet');
            await expect(details.getByRole('heading')).toHaveText(MOTH);
            await expectAccessible(page, errors);
            await page.goto('about:blank');
        }
    });
}
