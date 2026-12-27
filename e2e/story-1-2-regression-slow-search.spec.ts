import { expect, test, type Page } from '@playwright/test';

import { logIn } from './support';

const box = (page: Page) => page.getByRole('searchbox');
const count = (page: Page) => page.getByTestId('match-count');

/** Types a search that gets no answer until something else is asked. */
async function searchSlowly(page: Page, text: string) {
    await page.route(
        (url) => url.pathname === '/shelf' && (url.searchParams.get('q') ?? '') === text,
        () => {},
        { times: 1 },
    );
    const asked = page.waitForRequest((request) => (new URL(request.url()).searchParams.get('q') ?? '') === text);
    await box(page).fill(text);
    await asked;
}

test.beforeEach(({ page }) => logIn(page, 'demo@example.test'));

test('story 1.2 regression: a filter chosen while a search loads keeps the search', async ({ page }) => {
    await page.getByRole('button', { name: /^Filters/ }).click();
    await searchSlowly(page, 'lantern');
    await expect(page.getByTestId('late-answer')).toContainText('No answer for "lantern" yet.');
    await page.getByLabel("Has a bottle that's").selectOption('sealed');
    await expect(count(page)).toHaveText('1 bourbon matches "lantern": Sealed bottles');
    await expect(box(page)).toHaveValue('lantern');
    await expect(page.getByTestId('late-answer')).toBeEmpty();

    await searchSlowly(page, 'owl');
    await page.getByRole('link', { name: 'Clear filters' }).click();
    await expect(count(page)).toHaveText('1 bourbon matches "owl"');
});

test('story 1.2 regression: a search that was just emptied stays away', async ({ page }) => {
    await page.getByRole('button', { name: /^Filters/ }).click();
    const status = page.getByLabel("Has a bottle that's");
    await box(page).fill('owl');
    await expect(count(page)).toHaveText('1 bourbon matches "owl"');
    await searchSlowly(page, '');
    await status.selectOption('open');
    await expect(count(page)).toHaveText('2 bourbons match: Open bottles');
    await expect(box(page)).toHaveValue('');

    // Not even sent yet.
    await box(page).fill('owl');
    await expect(count(page)).toContainText('"owl"');
    await box(page).fill('');
    await page.getByRole('link', { name: 'Clear filters' }).click();
    await expect(count(page)).toBeEmpty();
    await expect(page.getByTestId('shelf-row')).toHaveCount(3);
});

test('story 1.2 regression: another order chosen while a search loads keeps the search', async ({ page }) => {
    await searchSlowly(page, 'lantern');
    // The one it has already: other tests look at this person's stash at the same moment.
    await page.getByLabel('Sort', { exact: true }).dispatchEvent('change');
    await expect(count(page)).toHaveText('1 bourbon matches "lantern"');
    await expect(box(page)).toHaveValue('lantern');
});
