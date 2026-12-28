import { expect, test, type Page } from '@playwright/test';

import {
    addBottles,
    collectConsoleErrors,
    logIn,
    newAccount,
    openBourbon,
    rate,
    signUpNew,
    type Account,
} from './support';

const sort = (page: Page) => page.getByLabel('Sort', { exact: true });
const names = (page: Page) => page.getByTestId('shelf-row').getByRole('link').filter({ hasNotText: 'Add bottle' });

/** Three bourbons: the last one by name is rated, the first by name has the lowest proof. */
async function fillShelf(page: Page, account: Account) {
    await signUpNew(page, account);
    for (const name of ['Velvet Plough', 'Ninth Fence', 'Tin Rooster Full Crow']) {
        await openBourbon(page, name);
        await addBottles(page);
        if (name === 'Velvet Plough') await rate(page, 4);
    }
    await page.goto('/shelf');
    // The one added last comes first.
    await expect(names(page)).toHaveText(['Tin Rooster Full Crow', 'Ninth Fence', 'Velvet Plough']);
}

test('story 1.3: the order I choose is the same next time and on another device', async ({
    page,
    browser,
    baseURL,
}) => {
    const errors = collectConsoleErrors(page);
    const account = newAccount();
    await fillShelf(page, account);
    await expect(sort(page).locator('option')).toHaveText([
        'Recently added',
        'Name A–Z',
        'My rating',
        'Rarity',
        'Proof',
        'Open first',
    ]);
    await expect(sort(page)).toHaveValue('recently_added');

    await sort(page).selectOption({ label: 'My rating' });
    await expect(names(page)).toHaveText(['Velvet Plough', 'Ninth Fence', 'Tin Rooster Full Crow']);
    await page.reload();
    await expect(sort(page)).toHaveValue('my_rating');

    const phone = await browser.newContext({ baseURL });
    const other = await phone.newPage();
    await logIn(other, account.email, account.password);
    await expect(names(other)).toHaveText(['Velvet Plough', 'Ninth Fence', 'Tin Rooster Full Crow']);
    // The last choice counts, wherever it was made.
    await sort(other).selectOption({ label: 'Proof' });
    await expect(names(other)).toHaveText(['Tin Rooster Full Crow', 'Velvet Plough', 'Ninth Fence']);
    await phone.close();
    await page.reload();
    await expect(sort(page)).toHaveValue('proof');
    expect(errors).toEqual([]);
});

test('story 1.3: a new order keeps the filters, and a search has its own order', async ({ page }) => {
    await fillShelf(page, newAccount());
    await page.goto('/shelf?rating=none');
    await sort(page).selectOption({ label: 'Proof' });
    await expect(names(page)).toHaveText(['Tin Rooster Full Crow', 'Ninth Fence']);
    await expect(page).toHaveURL(/\/shelf\?rating=none$/);

    await page.getByRole('searchbox').fill('ninth');
    await expect(page.getByTestId('shelf-result')).toHaveCount(1);
    await expect(sort(page)).toHaveCount(0);
});

test('story 1.3: when the connection drops, the page says so and shows the order it has', async ({ page, context }) => {
    await fillShelf(page, newAccount());
    await context.setOffline(true);
    await sort(page).selectOption({ label: 'Proof' });
    await expect(page.getByTestId('request-problem')).toContainText("Couldn't reach Bourbon Rack.");
    await expect(sort(page)).toHaveValue('recently_added');
    await context.setOffline(false);
});
