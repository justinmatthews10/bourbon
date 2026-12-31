import { expect, test } from '@playwright/test';

import { collectConsoleErrors, expectAccessible, expectNoSidewaysScroll, logIn } from './support';

test('sidebar: on a wide screen every page has it on the left, and it stays while scrolling', async ({ page }) => {
    const errors = collectConsoleErrors(page);
    await page.setViewportSize({ width: 1024, height: 600 });
    await logIn(page, 'admin@example.test');
    for (const [path, current] of [
        ['/shelf', 'Stash'],
        ['/catalog', 'Catalog'],
        ['/admin/catalog', 'Admin'],
        ['/profile', 'Admin User, your profile'],
    ]) {
        await page.goto(path);
        const sidebar = page.getByRole('banner');
        await expect(sidebar.locator('[aria-current]')).toHaveAccessibleName(current);
        await page.evaluate(() => window.scrollTo(0, document.body.scrollHeight));
        const box = (await sidebar.boundingBox())!;
        expect([box.x, box.y, box.height]).toEqual([0, 0, 600]);
        expect((await page.getByRole('main').boundingBox())!.x).toBeGreaterThanOrEqual(box.width);
        await expect(page.getByTestId('user-name')).toBeInViewport();
        await expectNoSidewaysScroll(page);
    }
    for (const colorScheme of ['light', 'dark'] as const) {
        await page.emulateMedia({ colorScheme });
        await expectAccessible(page, errors);
    }
});

test('sidebar: a smaller screen has the bar on top and the tabs at the bottom', async ({ page }) => {
    await page.setViewportSize({ width: 1023, height: 700 });
    await logIn(page, 'demo@example.test');
    const box = (await page.getByRole('banner').boundingBox())!;
    expect(box.width).toBe(1023);
    expect(box.height).toBeLessThan(80);
    await expect(page.getByRole('navigation', { name: 'Main' })).toHaveCount(1);
    await expect(page.getByRole('navigation', { name: 'Main' })).toBeInViewport();
});
