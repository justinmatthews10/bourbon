import { expect, test } from '@playwright/test';

import { collectConsoleErrors, expectAccessible, expectNoSidewaysScroll, logInAsDemo } from './support';

test('story_6_2_placeholder_in_nav: the navigation leads to what is coming, and on to the catalog', async ({
    page,
}) => {
    const errors = collectConsoleErrors(page);
    await logInAsDemo(page);
    const nav = page.getByRole('navigation', { name: 'Main' });
    const forYou = nav.getByRole('link', { name: 'For you', exact: true });
    await expect(forYou).not.toHaveAttribute('aria-current');
    await forYou.click();

    await expect(page).toHaveURL(/\/recommendations$/);
    await expect(page.getByRole('heading', { level: 1 })).toHaveText('Recommendations: coming soon');
    await expect(nav.locator('[aria-current]')).toHaveText('For you');
    await expect(forYou).toHaveAttribute('aria-current', 'page');
    for (const colorScheme of ['light', 'dark'] as const) {
        await page.emulateMedia({ colorScheme });
        await expectAccessible(page, errors);
    }

    await page.getByRole('link', { name: 'Browse the catalog' }).click();
    await expect(page.getByRole('heading', { level: 1, name: 'Catalog' })).toBeVisible();
});

test('story_6_2_placeholder_in_nav: it fits the narrowest phone', async ({ page }) => {
    await page.setViewportSize({ width: 320, height: 640 });
    await logInAsDemo(page);
    await page.goto('/recommendations');
    await expectNoSidewaysScroll(page);

    const items = page.getByTestId('tab-bar').getByRole('link');
    await expect(items).toHaveText(['Stash', 'Catalog', 'Friends', 'Stats', 'For you']);
    for (const item of await items.all()) {
        const { width, height } = (await item.boundingBox())!;
        expect(Math.min(width, height)).toBeGreaterThanOrEqual(44);
        // A label on two lines would make the bar taller.
        expect(height).toBeLessThan(60);
    }
});
