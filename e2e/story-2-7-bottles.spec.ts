import { expect, test, type Page } from '@playwright/test';

import {
    addBottles,
    collectConsoleErrors,
    expectAccessible,
    expectNoSidewaysScroll,
    openBourbon,
    signUpNew,
} from './support';

const NAME = 'Velvet Plough Bonded';

const status = (page: Page) => page.getByTestId('status');
const shelfState = (page: Page) => page.getByTestId('shelf-state');
const bottles = (page: Page) => page.getByTestId('bottle');
const undo = (page: Page) => page.getByTestId('undo');

async function openWithBottles(page: Page, count = 1) {
    await signUpNew(page);
    await openBourbon(page, NAME);
    await addBottles(page, count);
}

/** The day it is for this person, written the way the page does. */
const today = (page: Page) =>
    page.evaluate(() => new Intl.DateTimeFormat('en-US', { dateStyle: 'medium' }).format(new Date()));

test('story 2.7: open, finish and undo with one tap each', async ({ page }) => {
    const errors = collectConsoleErrors(page);
    await openWithBottles(page);
    const bottle = bottles(page);

    await bottle.getByRole('button', { name: /^Open this/ }).click();
    await expect(status(page)).toHaveText(`${NAME} opened.`);
    await expect(status(page)).toBeFocused();
    await expect(bottle).toContainText(`Opened ${await today(page)}`);
    await expect(undo(page)).toBeInViewport();

    await bottle.getByRole('button', { name: /^Finish this/ }).click();
    await expect(status(page)).toHaveText(`Last bottle of ${NAME} finished. Moved to Tasted.`);
    await expect(shelfState(page)).toHaveText('Tasted · 1 finished');
    await expect(bottle).toContainText(`Finished ${await today(page)}`);

    await undo(page).click();
    await expect(status(page)).toHaveText(`Undone. ${NAME} is open again.`);
    await expect(shelfState(page)).toHaveText('Owned · 1 open');
    await expect(undo(page)).toHaveCount(0);
    await bottle.getByRole('button', { name: /^Undo/ }).click();
    await expect(shelfState(page)).toHaveText('Owned · 1 sealed');
    expect(errors).toEqual([]);
});

test.describe('a day ahead of the server', () => {
    // Late in the evening in UTC, it's tomorrow already here.
    test.use({ timezoneId: 'Pacific/Kiritimati' });

    test("story 2.7: today is the person's own", async ({ page }) => {
        await openWithBottles(page);
        await bottles(page)
            .getByRole('button', { name: /^Open this/ })
            .click();
        await expect(bottles(page)).toContainText(`Opened ${await today(page)}`);
    });
});

test('story 2.7: another day, and a day that is not possible', async ({ page }) => {
    await openWithBottles(page);
    const bottle = bottles(page);
    await bottle.getByRole('button', { name: /on another day/ }).click();
    const day = page.getByLabel('Day you opened or finished it');
    await expect(day).toBeFocused();
    await expect(day).toHaveAccessibleDescription('Then tap Open or Finish.');
    await bottle.getByRole('button', { name: 'Cancel' }).click();
    await expect(day).toHaveCount(0);
    await expect(bottle.getByRole('button', { name: /on another day/ })).toBeFocused();
    await bottle.getByRole('button', { name: /on another day/ }).click();
    await day.fill('2026-04-05');
    await bottle.getByRole('button', { name: /^Open this/ }).click();
    await expect(bottle).toContainText('Opened Apr 5, 2026');

    await bottle.getByRole('button', { name: /on another day/ }).click();
    await page.getByLabel('Day you finished it').fill('2026-04-04');
    await bottle.getByRole('button', { name: /^Finish this/ }).click();
    await expect(bottle).toContainText("The finished date can't be before the opened date.");
    await expect(page.getByLabel('Day you finished it')).toHaveValue('2026-04-04');
    await page.getByLabel('Day you finished it').fill('2026-04-06');
    await bottle.getByRole('button', { name: /^Finish this/ }).click();
    await expect(bottle).toContainText('Finished Apr 6, 2026');
});

test('story 2.7: one tap from the stash, where the list stays put', async ({ page }) => {
    await openWithBottles(page, 3);
    await page.goto('/shelf');
    const row = page.getByTestId('shelf-row');
    const counts = page.getByTestId('bottle-counts');
    await expect(counts).toHaveText('3 sealed');
    const open = page.getByRole('button', { name: `Open one: ${NAME}` });
    expect((await open.boundingBox())!.height).toBeGreaterThanOrEqual(44);
    await open.click();
    await expect(counts).toHaveText('2 sealed · 1 open');
    await page.getByRole('button', { name: `Finish: ${NAME}` }).click();
    await expect(counts).toHaveText('2 sealed');
    await undo(page).click();
    await expect(counts).toHaveText('2 sealed · 1 open');
    await expect(row).toHaveCount(1);
});

test('story 2.7: another tab moved the bottle first', async ({ page, context }) => {
    await openWithBottles(page);
    const other = await context.newPage();
    await other.goto(page.url());
    await bottles(other)
        .getByRole('button', { name: /^Finish this/ })
        .click();
    await expect(shelfState(other)).toHaveText('Tasted · 1 finished');

    await bottles(page)
        .getByRole('button', { name: /^Open this/ })
        .click();
    await expect(status(page)).toContainText('That bottle changed after you opened the page, so nothing was changed.');
    await expect(shelfState(page)).toHaveText('Tasted · 1 finished');
});

test('stories 2.7 and 2.8: accessible in light and dark, and fits the narrowest phone', async ({ page }) => {
    const errors = collectConsoleErrors(page);
    await openWithBottles(page, 11);
    const bourbon = page.url();
    await expect(bottles(page)).toHaveCount(10);
    await expect(shelfState(page)).toHaveText('Owned · 11 sealed');
    const pages = page.getByRole('navigation', { name: 'Pages of bottles' });
    await pages.getByRole('link', { name: 'Next' }).click();
    await expect(bottles(page)).toHaveCount(1);
    await pages.getByRole('link', { name: 'Previous' }).click();
    await expect(bottles(page)).toHaveCount(10);
    await bottles(page)
        .first()
        .getByRole('button', { name: /^Open this/ })
        .click();
    await expect(undo(page)).toBeVisible();
    await page.setViewportSize({ width: 320, height: 640 });
    for (const colorScheme of ['light', 'dark'] as const) {
        await page.emulateMedia({ colorScheme });
        await page.goto(bourbon);
        await bottles(page)
            .first()
            .getByRole('button', { name: /on another day/ })
            .click();
        await expectNoSidewaysScroll(page);
        await expectAccessible(page, errors);
        await page.goto('/shelf');
        await expectNoSidewaysScroll(page);
        await expectAccessible(page, errors);
        await page.goto(bourbon);
        await bottles(page)
            .first()
            .getByRole('link', { name: /^Change or remove/ })
            .click();
        await expect(page.getByTestId('bottle-form')).toBeVisible();
        await expectNoSidewaysScroll(page);
        await expectAccessible(page, errors);
    }
});
