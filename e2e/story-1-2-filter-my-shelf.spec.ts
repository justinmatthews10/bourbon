import { expect, test, type Page } from '@playwright/test';

import { collectConsoleErrors, expectAccessible, expectNoSidewaysScroll, logIn } from './support';

const filtersButton = (page: Page) => page.getByRole('button', { name: /^Filters/ });
const rows = (page: Page) => page.getByTestId('shelf-row');
const count = (page: Page) => page.getByTestId('match-count');
const choose = (page: Page, label: string, choice: string) => page.getByLabel(label).selectOption({ label: choice });

/** Nothing here changes the demo person's shelf: other tests look at it at the same moment. */
async function openFilters(page: Page) {
    await logIn(page, 'demo@example.test');
    await filtersButton(page).click();
    await expect(page.getByRole('group', { name: 'Filters' })).toBeVisible();
}

test('story 1.2: filters combine, and Back takes the last one off again', async ({ page }) => {
    const errors = collectConsoleErrors(page);
    await openFilters(page);
    await expect(rows(page)).toHaveCount(3);
    await choose(page, "Has a bottle that's", 'Open');
    await expect(count(page)).toHaveText('2 whiskeys match: Open bottles');
    await page.getByLabel('My latest rating').focus();
    await choose(page, 'My latest rating', '4 stars and up');
    await expect(count(page)).toHaveText('1 whiskey matches: Open bottles, 4 stars and up');
    await expect(rows(page)).toContainText('Lantern Moth Barrel Proof');
    await expect(filtersButton(page)).toHaveText('Filters (2)');
    // Where they were, ready for the next one.
    await expect(page.getByLabel('My latest rating')).toBeFocused();

    await page.reload();
    await expect(rows(page)).toHaveCount(1);
    await page.goBack();
    await expect(count(page)).toHaveText('2 whiskeys match: Open bottles');
    await expect(rows(page)).toHaveCount(2);

    // They stay on in another tab.
    await page.getByRole('link', { name: /^Tasted/ }).click();
    await expect(count(page)).toHaveText('Nothing here matches: Open bottles.');
    await expect(page.getByTestId('none-left')).toBeVisible();
    await page.getByRole('link', { name: 'Clear filters' }).click();
    await expect(rows(page)).toHaveCount(1);
    await expect(count(page)).toBeEmpty();
    await expect(filtersButton(page)).toBeFocused();
    await expect(page).toHaveURL(/\/shelf\?tab=tasted$/);
    expect(errors).toEqual([]);
});

test('story 1.2: on a phone, a choice shows what it leaves', async ({ page }) => {
    await page.setViewportSize({ width: 375, height: 667 });
    await openFilters(page);
    await choose(page, 'Style', 'Wheated');
    await expect(count(page)).toContainText('Wheated');
    await expect(count(page)).toBeInViewport({ ratio: 1 });
    await expect(page.getByRole('link', { name: 'Clear filters' })).toBeInViewport({ ratio: 1 });
});

test('story 1.2: filters narrow a search down, by state too', async ({ page }) => {
    await openFilters(page);
    await expect(page.getByLabel('In my stash as')).toHaveCount(0);
    await page.getByRole('searchbox').fill('distilling');
    await expect(count(page)).toHaveText('6 whiskeys match "distilling"');
    await choose(page, 'In my stash as', 'Tasted');
    await expect(count(page)).toHaveText('1 whiskey matches "distilling": Tasted');
    await choose(page, 'In my stash as', 'Finished');
    await expect(count(page)).toHaveText('2 whiskeys match "distilling": Finished');
    await choose(page, 'In my stash as', 'Tasted');
    await page.getByRole('searchbox').fill('owl');
    await expect(count(page)).toHaveText('1 whiskey matches "owl": Tasted');
    await page.getByRole('link', { name: 'Clear filters' }).click();
    await expect(count(page)).toHaveText('1 whiskey matches "owl"');
});

test('story 1.2: only what is on my shelf is offered', async ({ page }) => {
    await openFilters(page);
    const offered = (label: string) => page.getByLabel(label).locator('option').allInnerTexts();
    expect(await offered("Has a bottle that's")).toEqual(['Any', 'Sealed', 'Open', 'Finished']);
    expect(await offered('Style')).not.toContain('Bottled-in-bond');
    expect(await offered('Distillery')).not.toContain('Hollow Drum Distilling');
    expect(await offered('My latest rating')).toEqual([
        'Any',
        '4 stars and up',
        '3 stars and up',
        '2 stars and up',
        '1 star and up',
        'Not rated',
    ]);

    // A bookmark for something that's gone still says what it asks for.
    await page.goto('/shelf?distillery=Long+Gone&style=bottled_in_bond');
    await expect(count(page)).toHaveText('Nothing here matches: Bottled-in-bond, Long Gone.');
    await filtersButton(page).click();
    await expect(page.getByLabel('Distillery')).toHaveValue('Long Gone');
});

test('story 1.2: filters are accessible in light and dark, and fit the narrowest phone', async ({ page }) => {
    const errors = collectConsoleErrors(page);
    await openFilters(page);
    await page.setViewportSize({ width: 320, height: 640 });
    for (const colorScheme of ['light', 'dark'] as const) {
        await page.emulateMedia({ colorScheme });
        for (const path of ['/shelf?status=open&rating=4', '/shelf?q=heron&status=finished', '/shelf?rating=5']) {
            await page.goto(path);
            await filtersButton(page).click();
            await expectNoSidewaysScroll(page);
            await expectAccessible(page, errors);
        }
    }
});
