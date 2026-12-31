import { expect, test } from '@playwright/test';

import { signUpNew } from './support';

test('story 2.1 regression: the reason a form was refused is not behind the tab bar', async ({ page }) => {
    await signUpNew(page);
    for (const size of [
        { width: 375, height: 667 },
        { width: 390, height: 664 },
    ]) {
        await page.setViewportSize(size);
        await page.goto('/profile/delete');
        await page.locator('#password').fill('wrong password here');
        await page.getByTestId('delete-form').locator('[type=submit]').click();
        await expect(page.locator('#password')).toBeFocused();
        const reason = page.getByTestId('password-error');
        await expect(reason).not.toBeEmpty();

        const bar = (await page.getByTestId('tab-bar').boundingBox())!;
        await expect(async () => {
            const box = (await reason.boundingBox())!;
            expect(box.y + box.height).toBeLessThanOrEqual(bar.y);
        }).toPass({ timeout: 2000 });
    }
});
