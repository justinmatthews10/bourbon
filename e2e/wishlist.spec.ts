import { expect, test } from '@playwright/test';

import { collectConsoleErrors, expectAccessible, expectNoSidewaysScroll, logIn } from './support';

test('wishlist: shows what to look for, always as a list', async ({ page }) => {
    const errors = collectConsoleErrors(page);
    await logIn(page, 'demo@example.test');
    await page.getByRole('button', { name: 'Grid', exact: true }).click();
    await page.goto('/shelf?tab=wishlist');
    await expect(page.getByRole('heading', { name: 'Looking for' })).toBeVisible();
    await expect(page.getByRole('group', { name: 'View' })).toHaveCount(0);
    const row = page.getByTestId('shelf-row').filter({ hasText: 'Crooked Ladder Top Rung' });
    await expect(row).toContainText('Legendary ◆◆◆◆◆ · 130.2 proof · 0 / 1 found');
    await expect(row.getByRole('link', { name: 'Found it: Crooked Ladder Top Rung' })).toBeVisible();
    await expect(row.getByRole('button', { name: 'Mark as tasted: Crooked Ladder Top Rung' })).toBeVisible();
    for (const colorScheme of ['light', 'dark'] as const) {
        await page.emulateMedia({ colorScheme });
        for (const width of [320, 1024]) {
            await page.setViewportSize({ width, height: 700 });
            await expectNoSidewaysScroll(page);
            await expectAccessible(page, errors);
        }
    }
});
