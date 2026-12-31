import { randomUUID } from 'node:crypto';
import { expect, test, type Page } from '@playwright/test';

import { openDemoStats, part } from './analytics-support';
import {
    addBottles,
    collectConsoleErrors,
    expectAccessible,
    expectNoSidewaysScroll,
    importDrafts,
    logIn,
    openBourbon,
    openEntry,
    signUpNew,
} from './support';

const tile = (page: Page) => part(page, 'summary').getByTestId('at-store-prices');
const ownValue = (page: Page) => page.getByLabel('Your own value (optional), in dollars');

test('story_7_13: what the shelf costs at store prices', async ({ page }) => {
    const errors = collectConsoleErrors(page);
    await openDemoStats(page);
    await expect(tile(page).getByRole('term')).toHaveText('At store prices');
    await expect(tile(page).getByTestId('figure')).toHaveText('About $640');
    await expect(tile(page)).toContainText('Includes your own value for 2 bottles.');
    await expect(tile(page).getByTestId('note')).toHaveText('Not counted: 2 bottles without a store price.');
    await expect(part(page, 'summary').getByTestId('paid').getByTestId('figure')).toHaveText('$360');

    const source = part(page, 'summary').getByTestId('price-source');
    await expect(source).toContainText('estimates');
    await expect(source).toContainText('State of Iowa');
    await expect(source).toContainText('The oldest one here is from Jun 1, 2026.');
    await expect(source.getByRole('link', { name: 'CC BY 4.0' })).toHaveAttribute('href', /creativecommons\.org/);

    for (const colorScheme of ['light', 'dark'] as const) {
        await page.emulateMedia({ colorScheme });
        await expectAccessible(page, errors);
    }
    await page.setViewportSize({ width: 320, height: 640 });
    await expectNoSidewaysScroll(page);
});

test('story_7_13: my own value counts for a bottle without a store price', async ({ page }) => {
    const errors = collectConsoleErrors(page);
    await signUpNew(page);
    await openBourbon(page, 'Tin Rooster');
    await addBottles(page);
    await page.goto('/analytics');
    await expect(tile(page).getByTestId('figure')).toHaveText('No prices yet');
    await expect(tile(page)).toContainText(
        'None of your bottles has a store price yet. You can add your own value to a bottle.',
    );
    await expect(tile(page).getByTestId('note')).toHaveCount(0);

    await openBourbon(page, 'Tin Rooster');
    await page.getByRole('link', { name: /^Change or remove/ }).click();
    await ownValue(page).fill('45,50');
    await page.getByTestId('bottle-submit').click();
    await expect(page.getByTestId('own_value-error')).toHaveText('Enter an amount from 0 to 999,999.99, like 45.50.');
    await expect(ownValue(page)).toBeFocused();
    await expectAccessible(page, errors);
    await ownValue(page).fill('$45.50');
    await page.getByTestId('bottle-submit').click();
    await expect(page.getByTestId('status')).toHaveText('The bottle is saved.');

    await page.goto('/analytics');
    await expect(tile(page).getByTestId('figure')).toHaveText('About $46');
    await expect(tile(page)).toContainText('Includes your own value for 1 bottle.');
    await expect(part(page, 'summary').getByTestId('price-source')).toHaveCount(0);

    await openBourbon(page, 'Tin Rooster');
    await page.getByRole('link', { name: /^Change or remove/ }).click();
    await expect(ownValue(page)).toHaveValue('45.50');
    await ownValue(page).fill('');
    await page.getByTestId('bottle-submit').click();
    await expect(page.getByTestId('status')).toHaveText('The bottle is saved.');
    await page.goto('/analytics');
    await expect(tile(page)).toContainText('None of your bottles has a store price yet.');

    await openBourbon(page, 'Tin Rooster');
    await page.getByRole('button', { name: /^Finish this/ }).click();
    await expect(page.getByTestId('shelf-state')).toContainText('Tasted');
    await page.goto('/analytics');
    await expect(tile(page).getByTestId('figure')).toHaveText('Nothing on your shelf now');
    await expect(tile(page)).not.toContainText('own value');
});

test('story_7_13: an admin changes the store price of a whiskey', async ({ page }) => {
    const errors = collectConsoleErrors(page);
    const name = `Pewter Lantern ${randomUUID().slice(0, 8)}`;
    importDrafts([{ name, brand: name }]);
    await logIn(page, 'admin@example.test');
    await openEntry(page, name);
    const price = page.getByLabel('Store price, in dollars');
    await expect(price).toHaveValue('');
    await price.fill('0');
    await page.getByTestId('save').click();
    await expect(page.getByTestId('store_price-error')).toContainText('or leave it empty');
    await price.fill('$48');
    await page.getByTestId('save').click();
    await expect(page.getByTestId('status')).toHaveText('Your changes are saved.');
    await expect(price).toHaveValue('48.00');
    await expect(page.getByTestId('review-form')).toContainText('This one is from');
    await expectAccessible(page, errors);
});
