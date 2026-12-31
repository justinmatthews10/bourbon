import { expect, test } from '@playwright/test';

import { addBottles, openBourbon, signUpNew } from './support';

test('story 2.1 regression: Back to the page after adding does not say it again', async ({ page }) => {
    await signUpNew(page);
    await openBourbon(page, 'Ninth Fence');
    await addBottles(page);

    await page.getByRole('link', { name: 'View my stash' }).click();
    await expect(page).toHaveURL(/\/shelf$/);
    await page.goBack();
    await expect(page.getByTestId('shelf-state')).toHaveText('Owned · 1 sealed');
    await expect(page.getByTestId('status')).toHaveCount(0);
});
