import { expect, test } from '@playwright/test';

import { addBottles, holdFrames, openBourbon, signUpNew } from './support';

test.beforeEach(async ({ page }) => {
    await signUpNew(page);
    await openBourbon(page, 'Paper Heron');
});

// The heading used to take focus one frame after the tap. Typing that began before it went nowhere.
test('story 3.2 regression: a note typed right after opening the notes is not lost', async ({ page }) => {
    await page.getByTestId('rate').click();
    const release = await holdFrames(page);
    await page.getByTestId('add-notes').click();
    await expect(page.getByRole('heading', { name: 'Notes and flavors' })).toBeFocused();

    const nose = page.getByLabel('Nose');
    await nose.focus();
    await release();
    await page.keyboard.type('Honey on toast');
    await expect(nose).toHaveValue('Honey on toast');
});

test('story 2.7 regression: canceling another day moves focus at once, not later', async ({ page }) => {
    await addBottles(page);
    const bottle = page.getByTestId('bottle');
    const anotherDay = bottle.getByRole('button', { name: /on another day/ });
    await anotherDay.click();
    await holdFrames(page);
    await bottle.getByRole('button', { name: 'Cancel' }).click();
    await expect(anotherDay).toBeFocused();
});
