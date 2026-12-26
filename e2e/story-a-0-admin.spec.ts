import { expect, test } from '@playwright/test';

import { collectConsoleErrors, expectAccessible, logIn } from './support';

test('story A.0: an admin reaches the admin page from the header', async ({ page }) => {
    const errors = collectConsoleErrors(page);

    await logIn(page, 'admin@example.test');
    // The profile link stays big enough to tap, even next to the admin link on a small phone.
    await page.setViewportSize({ width: 320, height: 640 });
    const profile = await page.getByTestId('user-name').boundingBox();
    expect(profile?.width).toBeGreaterThanOrEqual(44);
    const overflow = await page.evaluate(() => document.documentElement.scrollWidth - window.innerWidth);
    expect(overflow).toBeLessThanOrEqual(0);

    await page.getByTestId('admin-link').click();

    await expect(page).toHaveURL(/\/admin$/);
    await expect(page.getByTestId('admin-empty')).toHaveText('Nothing to review yet.');
    await expectAccessible(page, errors);
});

test('story A.0: a normal user has no admin link and is refused', async ({ page }) => {
    await logIn(page, 'demo@example.test');
    await expect(page.getByTestId('admin-link')).toHaveCount(0);

    const response = await page.goto('/admin');

    expect(response?.status()).toBe(403);
    await expect(page.getByRole('heading', { level: 1 })).toHaveText("You don't have access to this page.");
});

test('story 0.3: the only admin is told why they cannot delete their account', async ({ page }) => {
    const errors = collectConsoleErrors(page);
    await logIn(page, 'admin@example.test');
    await page.goto('/profile/delete');

    await expect(page.getByTestId('only-admin')).toContainText("You're the only admin");
    await expect(page.getByTestId('delete-form')).toHaveCount(0);
    await expectAccessible(page, errors);
});
