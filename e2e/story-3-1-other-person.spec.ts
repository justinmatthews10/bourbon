import { expect, test, type Page } from '@playwright/test';

import { logIn, newAccount, openBourbon, signUpNew } from './support';

const NAME = 'Velvet Plough Bonded';
const OTHER_ACCOUNT = "You're logged in to a different account now, so nothing was changed.";

/** Logs out and in as someone new from another tab, while `page` stays open. */
async function changePersonInAnotherTab(page: Page, person: ReturnType<typeof newAccount>) {
    const other = await page.context().newPage();
    await other.goto('/shelf');
    await other.getByTestId('logout').click();
    await expect(other.getByTestId('welcome')).toBeVisible();
    await logIn(other, person.email, person.password);
    await other.close();
}

test('sec: what one person typed is not saved for, or shown to, whoever logs in from another tab', async ({
    page,
    browser,
}) => {
    const alex = { ...newAccount(), name: 'Alex Taster' };
    const sam = { ...newAccount(), name: 'Sam Porter' };
    const elsewhere = await browser.newContext();
    await signUpNew(await elsewhere.newPage(), sam);
    await signUpNew(page, alex);
    await openBourbon(page, NAME);
    const bourbon = page.url();

    await page.getByTestId('rate').click();
    await page.getByRole('slider', { name: 'Your rating' }).press('End');
    await page.getByTestId('add-notes').click();
    await page.getByLabel('Nose').fill("Alex's private note");
    await changePersonInAnotherTab(page, sam);
    await page.getByTestId('tasting-submit').click();

    await expect(page.getByTestId('status')).toContainText(OTHER_ACCOUNT);
    await expect(page.getByTestId('user-name')).toHaveAccessibleName('Sam Porter, your profile');
    await expect(page.getByRole('heading', { level: 1, name: 'Your stash' })).toBeVisible();
    await page.goto(bourbon);
    await expect(page.getByTestId('my-tastings')).toContainText('No tastings yet.');
    await page.getByTestId('rate').click();
    await page.getByTestId('add-notes').click();
    await expect(page.getByLabel('Nose')).toHaveValue('');

    // From here on it's Sam's own page, so Sam can add.
    await page.goto(`${bourbon}/shelf/create?state=owned`);
    await page.getByTestId('add-submit').click();
    await expect(page.getByTestId('shelf-state')).toHaveText('Owned · 1 sealed');
    await elsewhere.close();
});
