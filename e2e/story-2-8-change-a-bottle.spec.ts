import { expect, test, type Page } from '@playwright/test';

import { addBottles, collectConsoleErrors, expectAccessible, openBourbon, signUpNew } from './support';

const NAME = 'Velvet Plough Bonded';

const status = (page: Page) => page.getByTestId('status');
const shelfState = (page: Page) => page.getByTestId('shelf-state');
const bottles = (page: Page) => page.getByTestId('bottle');

test('story 2.8: change a bottle, and remove one added by mistake', async ({ page }) => {
    const errors = collectConsoleErrors(page);
    await signUpNew(page);
    await openBourbon(page, NAME);
    await page.getByRole('button', { name: 'Add to wishlist' }).click();
    await page.getByRole('link', { name: 'Found it' }).click();
    await page.getByTestId('add-submit').click();
    await bottles(page)
        .getByRole('button', { name: /^Open this/ })
        .click();
    await expect(shelfState(page)).toHaveText('Owned · 1 open');

    const change = bottles(page).getByRole('link', { name: /^Change or remove/ });
    await change.click();
    await page.getByLabel('Price you paid, in dollars').fill('$1,024.5');
    await page.getByLabel('Day you opened it').fill('2026-04-05');
    await page.getByLabel('Day you bought it').fill('2026-04-06');
    await page.getByTestId('bottle-submit').click();
    await expect(page.getByTestId('opened_on-error')).toHaveText("The opened date can't be before the purchase date.");
    await page.getByLabel('Day you bought it').fill('2026-04-01');
    await page.getByTestId('bottle-submit').click();
    await expect(status(page)).toHaveText('The bottle is saved.');
    await expect(bottles(page)).toContainText('$1024.50');
    await expect(bottles(page)).toContainText('Bought Apr 1, 2026 · Opened Apr 5, 2026');

    await change.click();
    const remove = page.getByTestId('remove-bottle');
    await remove.click();
    await expect(page.getByRole('alertdialog')).toContainText("This can't be undone.");
    await expectAccessible(page, errors);
    await page.keyboard.press('Escape');
    await expect(remove).toBeFocused();
    await remove.click();
    await page.getByTestId('remove-bottle-confirm').click();
    await expect(status(page)).toHaveText(`The bottle is removed. ${NAME} is on your wishlist.`);
    await expect(shelfState(page)).toHaveText('On your wishlist');

    await page.getByTestId('take-off').click();
    await page.getByTestId('take-off-confirm').click();
    await expect(status(page)).toHaveText(`${NAME} is off your wishlist.`);
    await expect(shelfState(page)).toHaveText('Not on your shelf');
});

test('story 2.8: a bottle changed in another tab keeps what was typed here', async ({ page, context }) => {
    await signUpNew(page);
    await openBourbon(page, NAME);
    await addBottles(page);
    await page.getByRole('link', { name: /^Change or remove/ }).click();
    const price = page.getByLabel('Price you paid, in dollars');
    await price.fill('55');
    const other = await context.newPage();
    await other.goto(page.url());
    await other.getByLabel('Store').fill('Corner Shop');
    await other.getByTestId('bottle-submit').click();
    await expect(status(other)).toHaveText('The bottle is saved.');

    await page.getByTestId('bottle-submit').click();
    await expect(page.getByTestId('form-error')).toContainText('nothing was saved');
    await expect(page.getByTestId('form-error')).toBeFocused();
    await expect(price).toHaveValue('55');
    await page.getByTestId('bottle-submit').click();
    await expect(status(page)).toHaveText('The bottle is saved.');
    await expect(bottles(page)).toContainText('$55.00');
});
