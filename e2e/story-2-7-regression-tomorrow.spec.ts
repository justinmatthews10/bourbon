import { expect, test } from '@playwright/test';

import { addBottles, openBourbon, signUpNew, tapStars, tomorrow } from './support';

const FUTURE = "That date's in the future. Pick today or earlier.";

test("stories 2.3, 2.7, 2.8 and 3.1 regression: no date field takes the person's own tomorrow", async ({ page }) => {
    const sent: string[] = [];
    page.on('request', (request) => {
        if (request.method() !== 'GET') sent.push(request.url());
    });
    await signUpNew(page);
    await openBourbon(page, 'Velvet Plough Bonded');
    const day = await tomorrow(page);

    await page.getByRole('link', { name: 'Add bottle' }).click();
    await page.getByRole('button', { name: /^Add price/ }).click();
    sent.length = 0;
    await page.getByLabel('Day you bought it').fill(day);
    await page.getByTestId('add-submit').click();
    await expect(page.getByTestId('purchase_date-error')).toHaveText(FUTURE);
    await expect(page.getByLabel('Day you bought it')).toBeFocused();
    await page.getByLabel('Day you bought it').fill('');
    await expect(page.getByTestId('purchase_date-error')).toBeEmpty();
    await page.goBack();
    await addBottles(page);
    sent.length = 0;

    const bottle = page.getByTestId('bottle');
    await bottle.getByRole('button', { name: /on another day/ }).click();
    await page.getByLabel('Day you opened or finished it').fill(day);
    for (const action of [/^Open this/, /^Finish this/]) {
        await bottle.getByRole('button', { name: action }).click();
        await expect(bottle).toContainText(FUTURE);
    }

    await page.getByTestId('rate').click();
    await tapStars(page, 4);
    await page.getByLabel('Date tasted').fill(day);
    await page.getByTestId('tasting-submit').click();
    await expect(page.getByTestId('tasted_on-error')).toHaveText(FUTURE);
    expect(sent).toEqual([]);

    await bottle.getByRole('button', { name: 'Cancel' }).click();
    await bottle.getByRole('button', { name: /^Open this/ }).click();
    await expect(page.getByTestId('status')).toContainText('opened.');
    // The rating isn't saved, so leaving it asks.
    page.once('dialog', (dialog) => void dialog.accept());
    await bottle.getByRole('link', { name: /^Change or remove/ }).click();
    sent.length = 0;
    await page.getByLabel('Day you bought it').fill(day);
    await page.getByLabel('Day you opened it').fill(day);
    await page.getByTestId('bottle-submit').click();
    await expect(page.getByTestId('purchase_date-error')).toHaveText(FUTURE);
    await expect(page.getByTestId('opened_on-error')).toHaveText(FUTURE);
    await expect(page.getByLabel('Day you bought it')).toBeFocused();
    expect(sent).toEqual([]);
});
