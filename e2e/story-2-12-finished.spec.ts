import { expect, test, type Page } from '@playwright/test';

import {
    addBottles,
    collectConsoleErrors,
    expectAccessible,
    expectNoSidewaysScroll,
    openBourbon,
    signUpNew,
} from './support';

const NAME = 'Ninth Fence';
const OTHER = 'Velvet Plough';

const tabs = (page: Page) => page.getByRole('navigation', { name: 'Your stash' });
const tab = (page: Page, name: string) => tabs(page).getByRole('link', { name: new RegExp(`^${name}`) });
const rows = (page: Page) => page.getByTestId('shelf-row');
/** A brand we haven't drawn gets a class, a drawn one a fill. */
const emptyGlass = (page: Page) =>
    page.locator('main path[class*="bottle-empty"], main path[fill="var(--bottle-empty)"]');
const thisMonth = (page: Page) =>
    page.evaluate(() => new Date().toLocaleDateString('en-US', { month: 'short', year: 'numeric' }));

/** One whiskey with its only bottle finished, and one with a finished and a sealed bottle. */
async function finishTwo(page: Page) {
    await signUpNew(page);
    for (const [name, bottles] of [
        [NAME, 1],
        [OTHER, 2],
    ] as const) {
        await openBourbon(page, name);
        await addBottles(page, bottles);
        await page
            .getByRole('button', { name: /^Finish this/ })
            .first()
            .click();
        await expect(page.getByTestId('status')).toContainText('finished');
    }
}

test('story 2.12: finished bottles have their own tab, as empty glass', async ({ page }) => {
    const errors = collectConsoleErrors(page);
    await finishTwo(page);
    await page.goto('/shelf');
    await expect(tabs(page).getByRole('link')).toHaveText(['Owned (1)', 'Finished (2)', 'Tasted (0)', 'Wishlist (0)']);
    await expect(emptyGlass(page)).toHaveCount(0);

    await tab(page, 'Finished').click();
    await expect(rows(page)).toHaveCount(2);
    await expect(emptyGlass(page)).toHaveCount(2);
    const month = await thisMonth(page);
    await expect(rows(page).filter({ hasText: NAME }).getByTestId('bottle-counts')).toHaveText(`Finished ${month}`);
    await expect(rows(page).filter({ hasText: OTHER }).getByTestId('bottle-counts')).toHaveText(
        `Finished ${month} · 1 sealed left`,
    );
    await expect(page.getByLabel('Sort', { exact: true }).locator('option').first()).toHaveText('Recently finished');
    // Only getting another one, not what's left to do with the ones that aren't finished.
    await expect(rows(page).getByRole('button', { name: /^(Open|Finish)/ })).toHaveCount(0);
    await expect(rows(page).getByRole('link', { name: /^Add bottle/ })).toHaveCount(2);

    // Finish the other bottle too.
    await openBourbon(page, OTHER);
    await page.getByRole('button', { name: /^Finish this/ }).click();
    await expect(page.getByTestId('shelf-state')).toHaveText('Finished · 2 bottles');
    await page.goto('/shelf?tab=finished');
    await expect(rows(page).filter({ hasText: OTHER }).getByTestId('bottle-counts')).toHaveText(
        `2 finished, last in ${month}`,
    );

    await tab(page, 'Tasted').click();
    await expect(page.getByTestId('shelf-empty')).toBeVisible();
    expect(errors).toEqual([]);
});

test('story 2.12: from the sheet onto the wishlist, and it stays under Finished', async ({ page }) => {
    await finishTwo(page);
    await page.setViewportSize({ width: 375, height: 700 });
    await page.goto('/shelf?tab=finished');
    await page.getByRole('button', { name: 'Grid', exact: true }).click();
    const month = await thisMonth(page);
    const slot = page.getByRole('button', { name: new RegExp(`^${NAME},`) });
    await expect(slot).toHaveAccessibleName(new RegExp(`Finished ${month}$`));
    await slot.click();
    const sheet = page.getByTestId('details-sheet');
    await expect(sheet.getByTestId('details-shelf')).toHaveText(`Finished ${month}`);
    await sheet.getByRole('button', { name: `Add to wishlist: ${NAME}` }).click();
    await expect(page.getByTestId('status')).toHaveText(`${NAME} is on your wishlist.`);
    await expect(sheet).toHaveCount(0);
    await expect(slot).toHaveAccessibleName(new RegExp(`Finished ${month} · on your wishlist$`));
    await expect(tab(page, 'Wishlist')).toContainText('1');
});

test('story 2.12: the empty tab, and all four on the narrowest phone in light and dark', async ({ page }) => {
    const errors = collectConsoleErrors(page);
    await finishTwo(page);
    await page.setViewportSize({ width: 320, height: 640 });
    for (const colorScheme of ['light', 'dark'] as const) {
        await page.emulateMedia({ colorScheme });
        for (const path of ['/shelf?tab=finished', '/shelf?tab=wishlist']) {
            await page.goto(path);
            await expectNoSidewaysScroll(page);
            await expectAccessible(page, errors);
        }
    }
    await page.goto(`/shelf?tab=finished&style=irish`);
    await expect(page.getByTestId('none-left')).toBeVisible();
});

test('story 2.12: nothing finished yet', async ({ page }) => {
    await signUpNew(page);
    await openBourbon(page, NAME);
    await addBottles(page);
    await page.goto('/shelf?tab=finished');
    await expect(page.getByTestId('shelf-empty')).toContainText('When you finish a bottle, it moves here.');
});
