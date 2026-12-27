import { expect, test, type Page } from '@playwright/test';

import { openBourbon, rate, signUpNew, tapStars } from './support';

test('story 3.2 regression: a missing date in an old tab still finds the newer change', async ({ page, context }) => {
    await signUpNew(page);
    await openBourbon(page, 'Lantern Moth Barrel');
    await rate(page, 4, '2026-02-01');
    await page.getByRole('link', { name: /^Edit the tasting/ }).click();
    await expect(page.getByTestId('tasting-form')).toBeVisible();
    const day = page.getByLabel('Date tasted');
    const save = () => page.getByTestId('tasting-submit').click();
    const forgetDate = async () => {
        await day.fill('');
        await save();
        await expect(page.getByText('Enter the date you tasted it.').first()).toBeVisible();
        await day.fill('2026-02-02');
    };

    const other = await context.newPage();
    await other.goto(page.url());
    await tapStars(other, 1);
    await other.getByTestId('tasting-submit').click();
    await expect(other.getByTestId('status')).toHaveText('Tasting saved.');

    await forgetDate();
    await save();
    await expect(page.getByTestId('form-error')).toContainText('This tasting changed after you opened the page');
    await expect(day).toHaveValue('2026-02-02');

    // Nothing else changed since, so another mistake doesn't get in the way.
    await forgetDate();
    await save();
    await expect(page.getByTestId('status')).toHaveText('Tasting saved.');
});

test('story 3.2 regression: after any number of newer changes, saving again still works', async ({ page, context }) => {
    await signUpNew(page);
    await openBourbon(page, 'Lantern Moth Barrel');
    await rate(page, 4, '2026-02-01');
    await page.getByRole('link', { name: /^Edit the tasting/ }).click();
    await expect(page.getByTestId('tasting-form')).toBeVisible();
    const save = (tab: Page) => tab.getByTestId('tasting-submit').click();
    const other = await context.newPage();
    for (const day of ['2026-02-02', '2026-02-03', '2026-02-04']) {
        await other.goto(page.url());
        await other.getByLabel('Date tasted').fill(day);
        await save(other);
        await expect(other.getByTestId('status')).toHaveText('Tasting saved.');

        const answered = page.waitForResponse((response) => response.request().method() === 'GET');
        await save(page);
        await (await answered).finished();
        await expect(page.getByTestId('form-error')).toContainText('This tasting changed after you opened the page');
        await expect(page.getByTestId('tasting-submit')).toBeEnabled();
    }
    await save(page);
    await expect(page.getByTestId('status')).toHaveText('Tasting saved.');
});
