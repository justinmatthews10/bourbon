import AxeBuilder from '@axe-core/playwright';
import { expect, test } from '@playwright/test';

test('harness: welcome page renders with no console errors or a11y violations', async ({ page }) => {
    const errors: string[] = [];
    page.on('console', (msg) => {
        if (msg.type() === 'error') errors.push(msg.text());
    });

    await page.goto('/');
    await expect(page.getByTestId('welcome')).toBeVisible();
    await expect(page.getByRole('heading', { level: 1, name: 'Bourbon' })).toBeVisible();

    await page.waitForLoadState('networkidle');
    // Before axe runs: it fetches the font stylesheet itself, which our security policy rightly blocks.
    expect(errors).toEqual([]);

    const results = await new AxeBuilder({ page }).withTags(['wcag2a', 'wcag2aa', 'wcag22aa']).analyze();
    expect(results.violations).toEqual([]);
});

test('harness: /up returns 200', async ({ request }) => {
    expect((await request.get('/up')).status()).toBe(200);
});
