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

test('story 3.1 regression: choosing stars after a refused save keeps focus on the stars', async ({ page }) => {
    await page.getByTestId('rate').click();
    await page.getByTestId('add-notes').click();
    await page.getByLabel('Nose').fill('W'.repeat(1001));
    await page.getByTestId('tasting-submit').click();
    await expect(page.getByTestId('nose-error')).not.toBeEmpty();
    const stars = page.getByRole('slider', { name: 'Your rating' });
    await expect(stars).toBeFocused();

    await page.keyboard.press('ArrowRight');
    await expect(page.getByTestId('stars-error')).toBeEmpty();
    await expect(stars).toBeFocused();
    await page.keyboard.press('ArrowRight');
    await expect(page.getByTestId('stars-chosen')).toHaveText('1 of 5 stars');
    await expect(page.getByTestId('nose-error')).not.toBeEmpty();
});

test('story 2.6 regression: a photo that finishes saving leaves someone typing alone', async ({ page }) => {
    await addBottles(page);
    await page.getByRole('link', { name: /^Add a photo of this/ }).click();
    let arrive = () => {};
    const waiting = new Promise<void>((resolve) => (arrive = resolve));
    await page.route('http://127.0.0.1:8333/**', async (route) => {
        await waiting;
        await route.continue();
    });
    await page.getByTestId('photo-file').setInputFiles('tests/fixtures/photos/bottle.jpg');
    const store = page.getByLabel('Store');
    await store.focus();
    await page.keyboard.type('Corner ');
    arrive();
    await expect(page.getByTestId('status')).toHaveText('Your photo is saved.');
    await page.keyboard.type('Shop');
    await expect(store).toHaveValue('Corner Shop');
});
