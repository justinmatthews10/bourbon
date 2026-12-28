import { expect, test } from '@playwright/test';

import { collectConsoleErrors, expectAccessible } from './support';

test('harness: welcome page renders with no console errors or a11y violations', async ({ page }) => {
    const errors = collectConsoleErrors(page);

    await page.goto('/');
    await expect(page.getByTestId('welcome')).toBeVisible();
    await expect(page.getByRole('heading', { level: 1, name: 'Bourbon Rack' })).toBeVisible();
    await expectAccessible(page, errors);
});

test('harness: /up returns 200', async ({ request }) => {
    expect((await request.get('/up')).status()).toBe(200);
});
