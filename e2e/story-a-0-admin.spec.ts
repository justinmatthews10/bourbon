import { expect, type Page, test } from '@playwright/test';

import { collectConsoleErrors, expectAccessible } from './support';

async function logIn(page: Page, email: string) {
    await page.goto('/login');
    await page.getByLabel('Email', { exact: true }).fill(email);
    await page.getByLabel('Password', { exact: true }).fill('password');
    await page.getByTestId('login-submit').click();
    await expect(page.getByTestId('user-name')).toBeVisible();
}

test('story A.0: an admin reaches the admin page from the header', async ({ page }) => {
    const errors = collectConsoleErrors(page);

    await logIn(page, 'admin@example.test');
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
