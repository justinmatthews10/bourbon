import { expect, test, type Page } from '@playwright/test';

import { addBottles, logIn, newAccount, openBourbon, rate, signUpNew } from './support';

const NAME = 'Marble Goose Wheated';
const heading = (page: Page, name: string) => page.getByRole('heading', { level: 1, name });
const row = (page: Page) => page.getByTestId('shelf-row');

async function openFromStash(page: Page) {
    await row(page).getByRole('link', { name: NAME }).click();
    await expect(heading(page, NAME)).toBeVisible();
}

/** Holds back what the page asks for after Back. Call what comes back to let it through. */
async function holdRefresh(page: Page, path: string) {
    let release = () => {};
    const held = new Promise<void>((done) => (release = done));
    await page.route(
        (url) => url.pathname === path,
        async (route) => {
            await held;
            await route.continue();
        },
        { times: 1 },
    );
    const answered = page.waitForResponse((response) => new URL(response.url()).pathname === path);

    return async () => {
        release();
        await (await answered).finished();
    };
}

test('story 2.7 regression: Back to the stash shows a bottle opened and a rating given since', async ({ page }) => {
    await signUpNew(page);
    await openBourbon(page, NAME);
    await addBottles(page, 2);
    await page.goto('/shelf?status=sealed');
    await openFromStash(page);
    await page
        .getByRole('button', { name: /^Open this/ })
        .first()
        .click();
    await expect(page.getByTestId('shelf-state')).toHaveText('Owned · 1 sealed · 1 open');
    await rate(page, 4);

    await page.goBack();
    await expect(page.getByTestId('bottle-counts')).toHaveText('1 sealed · 1 open');
    await expect(row(page)).toContainText('4 of 5 stars');
    await expect(page).toHaveURL(/\/shelf\?status=sealed$/);
    await expect(page.getByTestId('match-count')).toHaveText('1 whiskey matches: Sealed bottles');

    // Nothing changed since, so Forward and Back again are as quick as before.
    const asked: string[] = [];
    page.on('request', (request) => request.headers()['x-inertia'] && asked.push(request.url()));
    await page.goForward();
    await expect(heading(page, NAME)).toBeVisible();
    await page.goBack();
    await expect(page.getByTestId('bottle-counts')).toHaveText('1 sealed · 1 open');
    expect(asked).toEqual([]);
});

test('story 2.3 regression: Back to the wishlist after finding it', async ({ page }) => {
    await signUpNew(page);
    await openBourbon(page, NAME);
    await page.getByRole('button', { name: 'Add to wishlist' }).click();
    await expect(page.getByTestId('shelf-state')).toHaveText('On your wishlist');
    await page.goto('/shelf?tab=wishlist');
    await page.getByRole('link', { name: NAME }).first().click();
    await expect(heading(page, NAME)).toBeVisible();
    await addBottles(page);
    await page.goBack();
    await page.goBack();
    await page.goBack();
    await expect(page).toHaveURL(/tab=wishlist$/);
    await expect(page.getByTestId('shelf-empty')).toContainText('Your wishlist is empty.');
});

test('story 2.4 regression: Back to a search shows the wishlist, at the same place', async ({ page }) => {
    await signUpNew(page);
    await page.goto('/catalog');
    await page.getByRole('searchbox').fill('a');
    await expect(page.getByTestId('result-count')).toContainText('"a"');
    const last = page.getByTestId('result').last();
    await last.scrollIntoViewIfNeeded();
    const place = await page.evaluate(() => window.scrollY);
    expect(place).toBeGreaterThan(0);
    await expect.poll(() => page.evaluate(() => history.state.documentScrollPosition?.top)).toBe(place);
    await last.click();
    await page.getByRole('button', { name: 'Add to wishlist' }).click();
    await expect(page.getByTestId('shelf-state')).toHaveText('On your wishlist');

    await page.goBack();
    await expect(last).toContainText('On your wishlist');
    await expect(page.getByRole('searchbox')).toHaveValue('a');
    // The last one is a line taller now.
    expect(Math.abs((await page.evaluate(() => window.scrollY)) - place)).toBeLessThan(40);
});

test('story 2.8 regression: Back to a bottle form fills it afresh, but never over typed text', async ({ page }) => {
    await signUpNew(page);
    await openBourbon(page, NAME);
    await addBottles(page);
    await page.getByRole('link', { name: /^Change or remove/ }).click();
    await expect(page.getByTestId('bottle-form')).toBeVisible();
    const form = new URL(page.url()).pathname;
    const size = page.getByLabel('Bottle size');
    const store = page.getByLabel('Store');
    const save = async () => {
        await page.getByTestId('bottle-submit').click();
        await expect(page.getByTestId('status')).toHaveText('The bottle is saved.');
    };
    await size.selectOption('1750');
    await save();

    await page.goBack();
    await expect(size).toHaveValue('1750');
    await store.fill('Corner Shop');
    await save();

    const release = await holdRefresh(page, form);
    await page.goBack();
    await store.fill('Typed at once');
    await release();
    await page.getByTestId('bottle-submit').click();
    // Its fields are from before the last save.
    await expect(page.getByTestId('form-error')).toContainText('This bottle changed after you opened the page');
    await expect(store).toHaveValue('Typed at once');
});

test("sec: what is typed after Back doesn't end up on the page of whoever logged in meanwhile", async ({
    page,
    browser,
}) => {
    const sam = { ...newAccount(), name: 'Sam Porter' };
    const elsewhere = await browser.newContext();
    await signUpNew(await elsewhere.newPage(), sam);
    await elsewhere.close();
    await signUpNew(page);
    await page.goto('/suggestions/create');
    await page.getByRole('link', { name: 'Back to the catalog' }).click();
    await expect(heading(page, 'Catalog')).toBeVisible();

    const other = await page.context().newPage();
    await other.goto('/shelf');
    await other.getByTestId('logout').click();
    await expect(other.getByTestId('welcome')).toBeVisible();
    await logIn(other, sam.email, sam.password);

    const release = await holdRefresh(page, '/suggestions/create');
    await page.goBack();
    await page.getByLabel('Name', { exact: true }).fill('A private find');
    await release();
    await expect(page.getByTestId('user-name')).toHaveAccessibleName('Sam Porter, your profile');
    await expect(page.getByLabel('Name', { exact: true })).toHaveValue('');
});

test('story 2.7 regression: Back without a connection still shows the page', async ({ page, context }) => {
    await signUpNew(page);
    await openBourbon(page, NAME);
    await addBottles(page);
    await page.goto('/shelf');
    await openFromStash(page);
    await page.getByRole('button', { name: /^Open this/ }).click();
    await expect(page.getByTestId('shelf-state')).toHaveText('Owned · 1 open');
    await context.setOffline(true);
    const failed = page.waitForEvent('requestfailed');
    await page.goBack();
    await failed;
    await expect(row(page)).toBeVisible();
    await expect(page.getByTestId('request-problem')).toBeEmpty();
});

test('story 2.8 regression: a question opened right after Back stays, and removes only what it was about', async ({
    page,
    context,
}) => {
    await signUpNew(page);
    await openBourbon(page, NAME);
    await rate(page, 4, '2026-02-01');
    const bourbon = new URL(page.url()).pathname;
    await page.getByRole('link', { name: /^Edit the tasting/ }).click();
    await expect(page.getByTestId('tasting-form')).toBeVisible();
    const edit = page.url();
    const other = await context.newPage();
    await other.goto(edit);
    await other.getByLabel('Date tasted').fill('2026-02-02');
    await other.getByTestId('tasting-submit').click();
    await expect(other.getByTestId('status')).toHaveText('Tasting saved.');

    const release = await holdRefresh(page, bourbon);
    await page.goBack();
    const question = page.getByTestId('remove-tasting-dialog');
    await page.getByTestId('remove-tasting').click();
    await expect(question).toBeVisible();
    await release();
    await expect(page.getByTestId('tasting')).toContainText('Feb 2, 2026');
    await expect(question).toBeVisible();

    // It was asked about the rating as it was before the other tab's change.
    await page.getByTestId('remove-tasting-confirm').click();
    await expect(question).toBeHidden();
    await expect(page.getByTestId('status')).toContainText("so it wasn't removed");
    await expect(page.getByTestId('status')).toBeFocused();
    await expect(page.getByTestId('tasting')).toHaveCount(1);
    await page.getByTestId('remove-tasting').click();
    await page.getByTestId('remove-tasting-confirm').click();
    await expect(page.getByTestId('status')).toContainText('Tasting removed.');
});
