import { expect, test, type Page } from '@playwright/test';

import { logInAsDemo } from './support';

async function openBourbon(page: Page, name: string) {
    await page.goto(`/catalog?q=${encodeURIComponent(name)}`);
    await page.getByTestId('result').first().click();
    await expect(page.getByRole('heading', { level: 1, name })).toBeVisible();
}

test('story 2.2: the bourbon page lists its releases, and says nothing when there are none', async ({ page }) => {
    await logInAsDemo(page);

    await openBourbon(page, 'Lantern Moth Barrel Proof');
    const releases = page.getByTestId('releases').getByRole('listitem');
    await expect(releases.filter({ hasText: 'Corner Shop barrel 12' })).toContainText(
        'Store or barrel pick · 116.05 proof',
    );
    await expect(releases.filter({ hasText: 'Corner Shop barrel 12' }).getByTestId('rarity')).toHaveCount(0);

    await openBourbon(page, 'Tin Rooster Full Crow');
    await expect(page.getByTestId('releases')).toHaveCount(0);
    await expect(page.getByRole('heading', { name: 'Releases' })).toHaveCount(0);
});
