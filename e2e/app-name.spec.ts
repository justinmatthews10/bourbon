import { expect, test } from '@playwright/test';

import { logIn } from './support';

const NAME = 'Bourbon Rack';

test("the app's name is in the tab, in the header and under a home-screen icon", async ({ page }) => {
    await page.goto('/login');
    await expect(page).toHaveTitle(`Log in - ${NAME}`);
    await expect(page.locator('meta[name="apple-mobile-web-app-title"]')).toHaveAttribute('content', NAME);
    await page.goto('/nothing-here');
    await expect(page).toHaveTitle(`Error - ${NAME}`);
});

for (const { width, email, lines } of [
    { width: 320, email: 'demo@example.test', lines: 1 },
    { width: 375, email: 'admin@example.test', lines: 1 },
    // An admin has a link more. On the narrowest phones the name then takes two lines, and the bar stays as high.
    { width: 320, email: 'admin@example.test', lines: 2 },
])
    test(`the header fits at ${width}px for ${email}`, async ({ page }) => {
        await page.setViewportSize({ width, height: 700 });
        await logIn(page, email);
        await page.goto('/shelf');
        const name = page.getByRole('link', { name: NAME, exact: true });
        await expect(name).toBeVisible();
        const taken = await name.evaluate((link) => {
            const text = document.createRange();
            text.selectNodeContents(link);

            return new Set([...text.getClientRects()].map((line) => Math.round(line.top))).size;
        });
        expect(taken).toBe(lines);
        expect((await name.boundingBox())!.height).toBe(44);
        expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBe(width);
    });
