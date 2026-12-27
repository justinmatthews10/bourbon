import { expect, test } from '@playwright/test';

import { logIn } from './support';

test('story 1.3 regression: a list to choose from shows when the keyboard is on it', async ({ page }) => {
    await logIn(page, 'demo@example.test');
    const sort = page.getByLabel('Sort', { exact: true });
    const outline = () => sort.evaluate((list) => getComputedStyle(list).outline);
    const before = await outline();
    // Safari skips everything but text fields without Alt.
    const next = test.info().project.name.startsWith('webkit') ? 'Alt+Tab' : 'Tab';
    await expect(async () => {
        await page.keyboard.press(next);
        await expect(sort).toBeFocused({ timeout: 50 });
    }).toPass({ intervals: [0] });
    // Not a shadow: Safari doesn't draw one on these.
    expect(await outline()).toMatch(/3px solid|solid 3px/);
    expect(await outline()).not.toBe(before);
});
