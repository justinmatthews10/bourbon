import { test } from '@playwright/test';
import { openBourbon, signUpNew } from './support';
test('wild', async ({ page }) => {
    test.setTimeout(170000);
    await signUpNew(page);
    await openBourbon(page, 'Paper Heron');
    let lost = 0,
        late = 0,
        n = 0;
    const end = Date.now() + 100000;
    while (Date.now() < end) {
        n++;
        await page.getByTestId('rate').click();
        await page.getByTestId('add-notes').click();
        await page.getByLabel('Nose').fill('Honey on toast');
        if ((await page.getByLabel('Nose').inputValue()) === '') {
            lost++;
            if (await page.evaluate(() => document.activeElement?.id === 'notes-heading')) late++;
        }
        await page.getByRole('button', { name: 'Cancel' }).click();
    }
    console.log(`tries ${n}, lost ${lost}, of which the heading had taken focus ${late}`);
});
