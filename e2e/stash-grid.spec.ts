import { expect, test, type Page } from '@playwright/test';

import {
    addBottles,
    collectConsoleErrors,
    expectAccessible,
    expectNoSidewaysScroll,
    logIn,
    openBourbon,
    signUpNew,
} from './support';

const MOTH = 'Lantern Moth Barrel Proof';
const PHONE = { width: 375, height: 700 };
const DESKTOP = { width: 1280, height: 800 };

const slots = (page: Page) => page.getByTestId('slot');
const slot = (page: Page, name: string) => page.getByRole('button', { name: new RegExp(`^${name},`) });
const details = (page: Page) => page.getByTestId('details');
const sheet = (page: Page) => page.getByTestId('details-sheet');
const view = (page: Page, name: 'Grid' | 'List') => page.getByRole('button', { name, exact: true });
/** WebKit's Tab key skips links and buttons. With Alt it doesn't. */
const tab = () => (test.info().project.name.startsWith('webkit') ? 'Alt+Tab' : 'Tab');

/** Tests that only look use the demo person. Those that change something sign up. */
async function openGrid(page: Page, size: typeof PHONE) {
    await page.setViewportSize(size);
    await logIn(page, 'demo@example.test');
    await view(page, 'Grid').click();
    await expect(slots(page)).toHaveCount(3);
}

async function openOwnGrid(page: Page, size: typeof PHONE, names: string[], bottles = 1) {
    await signUpNew(page);
    for (const name of names) {
        await openBourbon(page, name);
        await addBottles(page, bottles);
    }
    await page.setViewportSize(size);
    await page.goto('/shelf');
    await view(page, 'Grid').click();
    await expect(slots(page)).toHaveCount(names.length);
}

test('story_1_3_sort_applies_to_grid_and_list', async ({ page }) => {
    await openOwnGrid(page, PHONE, ['Velvet Plough', 'Ninth Fence', 'Tin Rooster Full Crow']);
    const inGrid = () => slots(page).evaluateAll((all) => all.map((one) => one.ariaLabel!.split(',')[0]));
    await expect.poll(inGrid).toEqual(['Tin Rooster Full Crow', 'Ninth Fence', 'Velvet Plough']);
    await page.getByLabel('Sort', { exact: true }).selectOption({ label: 'Proof' });
    const byProof = ['Tin Rooster Full Crow', 'Velvet Plough', 'Ninth Fence'];
    await expect.poll(inGrid).toEqual(byProof);
    await view(page, 'List').click();
    const rows = page.getByTestId('shelf-row');
    for (const [index, name] of byProof.entries()) await expect(rows.nth(index)).toContainText(name);
});

test('stash grid: this device remembers the view, and a search is always a list', async ({ page }) => {
    await openGrid(page, PHONE);
    await page.reload();
    await expect(view(page, 'Grid')).toHaveAttribute('aria-pressed', 'true');
    await expect(slots(page)).toHaveCount(3);
    await page.getByRole('searchbox').fill('moth');
    await expect(page.getByTestId('shelf-result')).toHaveCount(1);
    await expect(slots(page)).toHaveCount(0);
    await page.goto('/shelf?status=open');
    await expect(slots(page)).toHaveCount(2);
});

test('stash grid: on a phone, a slot opens a sheet with the facts', async ({ page }) => {
    const errors = collectConsoleErrors(page);
    await openGrid(page, PHONE);
    await expect(slot(page, MOTH)).toHaveAccessibleName(`${MOTH}, Epic, Owned · 2 sealed · 1 open`);
    await slot(page, MOTH).click();
    await expect(sheet(page).getByRole('heading', { name: MOTH })).toBeVisible();
    for (const fact of [
        'Epic ◆◆◆◆',
        'Straight bourbon, Wheated, Cask strength',
        '118.6 proof · 10 years',
        'Mashbill: 70% corn, 20% wheat, 10% barley',
        'Owned · 2 sealed · 1 open',
        'Your rating: 4.5 of 5 stars',
    ])
        await expect(sheet(page)).toContainText(fact);

    await page.keyboard.press('Escape');
    await expect(sheet(page)).toHaveCount(0);
    await expect(slot(page, MOTH)).toBeFocused();
    await slot(page, MOTH).click();
    await sheet(page).getByRole('button', { name: 'Close' }).click();
    await expect(sheet(page)).toHaveCount(0);
    // Beside the sheet, on the page behind it.
    await slot(page, MOTH).click();
    await page.mouse.click(180, 20);
    await expect(sheet(page)).toHaveCount(0);
    expect(errors).toEqual([]);
});

test('stash grid: opening and finishing from the sheet makes way for the message and its Undo', async ({ page }) => {
    await openOwnGrid(page, PHONE, ['Ninth Fence']);
    await slot(page, 'Ninth Fence').click();
    await sheet(page).getByRole('button', { name: 'Open: Ninth Fence' }).click();
    await expect(page.getByTestId('status')).toHaveText('Ninth Fence opened.');
    await expect(sheet(page)).toHaveCount(0);
    await expect(page.getByTestId('status')).toBeFocused();

    // The last one leaves this tab. Undo brings it back, without opening it again.
    await slot(page, 'Ninth Fence').click();
    await sheet(page).getByRole('button', { name: 'Finish: Ninth Fence' }).click();
    await expect(page.getByTestId('status')).toHaveText('Last bottle finished. Moved to Tasted.');
    await expect(page.getByTestId('shelf-empty')).toBeVisible();
    await page.getByTestId('undo').click();
    await expect(slot(page, 'Ninth Fence')).toBeVisible();
    await expect(sheet(page)).toHaveCount(0);
});

test('stash grid: without a connection, the sheet says so', async ({ page, context }) => {
    await openOwnGrid(page, PHONE, ['Ninth Fence']);
    await slot(page, 'Ninth Fence').click();
    await context.setOffline(true);
    await sheet(page).getByRole('button', { name: 'Open: Ninth Fence' }).click();
    await expect(sheet(page).getByTestId('request-problem')).toContainText("Couldn't reach Bourbon.");
    await context.setOffline(false);
});

test('stash grid: on a wide screen, pointing previews and a click keeps', async ({ page }) => {
    const errors = collectConsoleErrors(page);
    await openGrid(page, DESKTOP);
    // Off the list, which the pointer may have been on since the login button.
    await page.getByTestId('user-name').hover();
    await expect(details(page)).toContainText('Point at a bottle');
    await slot(page, MOTH).hover();
    await expect(details(page).getByRole('heading')).toHaveText(MOTH);

    // The pointer can move over to the details without losing them.
    await details(page).getByRole('link').hover();
    await expect(details(page).getByRole('heading')).toHaveText(MOTH);
    await page.getByTestId('user-name').hover();
    await expect(details(page)).toContainText('Point at a bottle');

    await slot(page, MOTH).click();
    await expect(slot(page, MOTH)).toHaveAttribute('aria-pressed', 'true');
    await slot(page, 'Paper Heron').hover();
    await expect(details(page).getByRole('heading')).toHaveText('Paper Heron');
    await page.getByTestId('user-name').hover();
    await expect(details(page).getByRole('heading')).toHaveText(MOTH);
    await page.keyboard.press('Escape');
    await expect(details(page)).toContainText('Point at a bottle');
    await expect(slot(page, MOTH)).toHaveAttribute('aria-pressed', 'false');
    await expect(sheet(page)).toHaveCount(0);

    // Beside the list too, where the buttons are in the rows already.
    await view(page, 'List').click();
    await page.getByTestId('shelf-row').filter({ hasText: MOTH }).hover();
    await expect(details(page).getByRole('heading')).toHaveText(MOTH);
    await expect(details(page).getByRole('button')).toHaveCount(0);
    expect(errors).toEqual([]);
});

test('stash grid: everything works with the keyboard', async ({ page }) => {
    await openGrid(page, DESKTOP);
    await view(page, 'List').focus();
    await page.keyboard.press(tab());
    await expect(slots(page).nth(0)).toBeFocused();
    await expect(details(page).getByRole('heading')).toHaveText('Ninth Fence');
    await page.keyboard.press('ArrowRight');
    await expect(slots(page).nth(1)).toBeFocused();
    await expect(details(page).getByRole('heading')).toHaveText('Paper Heron');
    await page.keyboard.press('End');
    await expect(slots(page).nth(2)).toBeFocused();
    await page.keyboard.press('ArrowRight');
    await expect(slots(page).nth(2)).toBeFocused();
    await page.keyboard.press('Home');
    await expect(slots(page).nth(0)).toBeFocused();

    await page.keyboard.press('Enter');
    await expect(details(page).getByRole('group', { name: 'Ninth Fence' })).toBeFocused();
    await page.keyboard.press(tab());
    await expect(details(page).getByRole('button', { name: 'Open: Ninth Fence' })).toBeFocused();
    await page.keyboard.press('Escape');
    await expect(slots(page).nth(0)).toBeFocused();
    await expect(slots(page).nth(0)).toHaveAttribute('aria-pressed', 'false');
});

test('stash grid: up and down follow the rows', async ({ page }) => {
    await openOwnGrid(page, PHONE, [
        'Velvet Plough',
        'Ninth Fence',
        'Paper Heron',
        'Salt Owl',
        'Sleepy Anvil',
        'Tin Rooster',
    ]);
    await slots(page).nth(0).focus();
    await page.keyboard.press('ArrowDown');
    await expect(slots(page).nth(5)).toBeFocused();
    await page.keyboard.press('ArrowUp');
    await expect(slots(page).nth(0)).toBeFocused();
});

for (const colorScheme of ['light', 'dark'] as const) {
    test(`stash grid: accessible in ${colorScheme}, and fits every screen`, async ({ page }) => {
        const errors = collectConsoleErrors(page);
        await page.emulateMedia({ colorScheme });
        await openGrid(page, PHONE);
        for (const [width, perRow] of [
            [320, 5],
            [640, 8],
            [1024, 6],
        ]) {
            await page.setViewportSize({ width, height: 800 });
            await page.goto('/shelf');
            await expect(slots(page)).toHaveCount(3);
            const columns = await page
                .getByTestId('stash-grid')
                .evaluate((grid) => getComputedStyle(grid).gridTemplateColumns.split(' ').length);
            expect(columns).toBeGreaterThanOrEqual(perRow);
            await expectNoSidewaysScroll(page);
            await expectAccessible(page, errors);
            await slot(page, MOTH).click();
            await expect((width < 1024 ? sheet(page) : details(page)).getByRole('heading')).toHaveText(MOTH);
            await expectNoSidewaysScroll(page);
            await expectAccessible(page, errors);
        }
    });
}
