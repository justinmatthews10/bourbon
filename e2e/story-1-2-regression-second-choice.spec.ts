import { expect, test, type Page } from '@playwright/test';

import { addBottles, logIn, openBourbon, signUpNew } from './support';

const box = (page: Page) => page.getByRole('searchbox');
const count = (page: Page) => page.getByTestId('match-count');
const rows = (page: Page) => page.getByTestId('shelf-row');
const sort = (page: Page) => page.getByLabel('Sort', { exact: true });
const status = (page: Page) => page.getByLabel("Has a bottle that's");
const style = (page: Page) => page.getByLabel('Style');

/** The next thing asked of the stash gets no answer, so the choice after it is made while it loads. */
async function chooseSlowly(page: Page, choose: () => Promise<unknown>) {
    let reached = () => {};
    const asked = new Promise<void>((done) => (reached = done));
    await page.route(
        (url) => url.pathname.startsWith('/shelf'),
        () => reached(),
        { times: 1 },
    );
    await choose();
    await asked;
}

/** Nothing here changes the demo person's shelf: other tests look at it at the same moment. */
async function openFilters(page: Page) {
    await logIn(page, 'demo@example.test');
    await page.getByRole('button', { name: /^Filters/ }).click();
    await expect(rows(page)).toHaveCount(3);
}

test('story 1.2 regression: a second filter keeps the one that still loads', async ({ page }) => {
    await openFilters(page);
    await chooseSlowly(page, () => status(page).selectOption('open'));
    await expect(status(page)).toHaveValue('open');
    await style(page).selectOption('wheated');
    await expect(count(page)).toContainText(': Open bottles, Wheated');
    await expect(status(page)).toHaveValue('open');

    // Taking one off while another loads.
    await chooseSlowly(page, () => page.getByLabel('My latest rating').selectOption('none'));
    await style(page).selectOption('');
    await expect(count(page)).toContainText(': Open bottles, Not rated');
    await expect(style(page)).toHaveValue('');

    // Back goes through what the page has shown.
    await page.goBack();
    await expect(count(page)).toContainText(': Open bottles, Wheated');
    await page.goBack();
    await expect(count(page)).toBeEmpty();
    await expect(rows(page)).toHaveCount(3);
});

test('story 1.2 regression: a search keeps the filter that still loads', async ({ page }) => {
    await openFilters(page);
    await chooseSlowly(page, () => status(page).selectOption('sealed'));
    await box(page).fill('lantern');
    await expect(count(page)).toHaveText('1 whiskey matches "lantern": Sealed bottles');
    await page.goBack();
    await expect(count(page)).toBeEmpty();
    await expect(box(page)).toHaveValue('');
    await expect(rows(page)).toHaveCount(3);
});

test('story 1.2 regression: another tab keeps the filter and the search that still load', async ({ page }) => {
    await openFilters(page);
    await chooseSlowly(page, () => status(page).selectOption('open'));
    await page.getByRole('link', { name: /^Tasted/ }).click();
    await expect(page).toHaveURL(/\/shelf\?tab=tasted&status=open$/);
    await expect(count(page)).toHaveText('Nothing here matches: Open bottles.');

    await page.getByRole('link', { name: 'Clear filters' }).click();
    await expect(count(page)).toBeEmpty();
    await chooseSlowly(page, () => box(page).fill('owl'));
    await page.getByRole('link', { name: /^Owned/ }).click();
    await expect(count(page)).toHaveText('1 whiskey matches "owl"');
    await expect(box(page)).toHaveValue('owl');
});

test('story 1.2 regression: a filter that got no answer is not shown as chosen', async ({ page }) => {
    await openFilters(page);
    await page.route('**/shelf?status=open', (route) => route.abort());
    await status(page).selectOption('open');
    await expect(page.getByTestId('request-problem')).toContainText("Couldn't reach Bourbon Rack.");
    await expect(status(page)).toHaveValue('');
});

test('story 1.3 regression: an order and a filter keep each other while one loads', async ({ page }) => {
    await signUpNew(page);
    for (const name of ['Velvet Plough Bonded', 'Marble Goose Wheated']) {
        await openBourbon(page, name);
        await addBottles(page);
    }
    await page.goto('/shelf');
    await page.getByRole('button', { name: /^Filters/ }).click();
    await expect(rows(page).first()).toContainText('Marble Goose');

    await chooseSlowly(page, () => status(page).selectOption('sealed'));
    await sort(page).selectOption('name');
    await expect(count(page)).toHaveText('2 whiskeys match: Sealed bottles');
    await expect(sort(page)).toHaveValue('name');

    await chooseSlowly(page, () => sort(page).selectOption('proof'));
    await status(page).selectOption('');
    await expect(count(page)).toBeEmpty();
    await expect(sort(page)).toHaveValue('proof');

    await chooseSlowly(page, () => sort(page).selectOption('recently_added'));
    await page.getByRole('link', { name: /^Tasted/ }).click();
    await expect(page.getByTestId('shelf-empty')).toBeVisible();
    await page.goto('/shelf');
    await expect(sort(page)).toHaveValue('recently_added');
});
