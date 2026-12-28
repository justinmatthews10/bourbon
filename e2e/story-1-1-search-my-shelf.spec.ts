import { expect, test, type Page } from '@playwright/test';

import {
    addBottles,
    collectConsoleErrors,
    expectAccessible,
    expectNoSidewaysScroll,
    logIn,
    openBourbon,
    signUpNew,
} from './support';

const search = (page: Page) => page.getByRole('searchbox', { name: 'Search your shelf' });
const results = (page: Page) => page.getByTestId('shelf-result');
const count = (page: Page) => page.getByTestId('match-count');

/** The demo person has one of everything. Nothing here changes it: other tests look at it at the same moment. */
const openDemoStash = async (page: Page) => {
    await logIn(page, 'demo@example.test');
    await expect(page.getByRole('heading', { level: 1, name: 'Your stash' })).toBeVisible();
};

test('story 1.1: three letters find it on the whole shelf, with its state, rating and bottles', async ({ page }) => {
    const errors = collectConsoleErrors(page);
    await openDemoStash(page);
    await search(page).pressSequentially('mot');
    await expect(count(page)).toHaveText('1 bourbon matches "mot"');
    await expect(results(page)).toContainText('Lantern Moth Barrel Proof');
    await expect(results(page).getByTestId('on-shelf')).toHaveText('Owned · 2 sealed · 1 open');
    await expect(results(page).getByTestId('my-rating')).toHaveText('Your rating: 4.5 of 5 stars');
    await expect(search(page)).toBeFocused();

    await search(page).fill('owl');
    await expect(results(page).getByTestId('on-shelf')).toHaveText('Tasted');
    await search(page).fill('goose');
    await expect(results(page).getByTestId('on-shelf')).toHaveText('On your wishlist');
    await expect(results(page).getByTestId('my-rating')).toHaveText('Not rated yet');

    // One step in the history: Back from the bourbon finds the search again, and reload keeps it.
    await results(page).click();
    await expect(page.getByRole('heading', { level: 1 })).toContainText('Marble Goose');
    await page.goBack();
    await expect(search(page)).toHaveValue('goose');
    await page.reload();
    await expect(results(page)).toHaveCount(1);

    await search(page).fill('');
    await expect(page.getByTestId('shelf')).toBeVisible();
    await expect(page).toHaveURL(/\/shelf$/);
    expect(errors).toEqual([]);
});

test('story 1.2: "killed" finds what I finished', async ({ page }) => {
    await openDemoStash(page);
    await search(page).fill('killed');
    await expect(count(page)).toHaveText('2 bourbons match "killed", finished bottles included');
    await expect(results(page).filter({ hasText: 'Tin Rooster' })).toContainText('Tasted · 1 finished');
    await expect(results(page).filter({ hasText: 'Paper Heron' })).toContainText('Owned · 1 open · 1 finished');
});

test('story 1.1: what is not on my shelf can be looked up in the catalog', async ({ page }) => {
    await openDemoStash(page);
    await search(page).fill('velvet');
    await expect(count(page)).toHaveText('Nothing on your shelf matches "velvet".');
    await page.getByRole('link', { name: 'Search the catalog' }).click();
    await expect(page.getByRole('searchbox')).toHaveValue('velvet');
    await expect(page.getByTestId('result')).toHaveCount(2);
});

test('story 1.1: while an answer is late or lost, the page says which search it still shows', async ({
    page,
    context,
}) => {
    await openDemoStash(page);
    const late = page.getByTestId('late-answer');
    await search(page).fill('velvet');
    await expect(count(page)).toContainText('"velvet"');
    await expect(late).toBeEmpty();

    let answer = () => {};
    const held = new Promise<void>((resolve) => (answer = resolve));
    await page.route('**/shelf?q=goose', async (route) => {
        await held;
        await route.continue();
    });
    await search(page).fill('goose');
    await expect(late).toHaveText('No answer for "goose" yet. This is still the one for "velvet".');
    answer();
    await expect(results(page)).toContainText('Marble Goose');
    await expect(late).toBeEmpty();

    await context.setOffline(true);
    await search(page).fill('moth');
    await expect(page.getByTestId('request-problem')).toContainText("Couldn't reach Bourbon Rack.");
    await expect(late).toHaveText('No answer for "moth" yet. This is still the one for "goose".');
    await context.setOffline(false);
    await search(page).press('Enter');
    await expect(results(page)).toContainText('Lantern Moth');
    await expect(late).toBeEmpty();
});

test('story 1.1: filters that hide the answer are named, and can be left out', async ({ page }) => {
    await openDemoStash(page);
    await page.goto('/shelf?q=moth&style=wheated&status=finished');
    const none = page.getByTestId('no-results');
    await expect(none).toContainText('Your filters are on, so they may be hiding it.');
    await expect(none.getByRole('link')).toHaveText(['Search without filters', 'Search the catalog']);
    // Open filters push that down on a phone. The way out beside the count stays in sight.
    await page.setViewportSize({ width: 375, height: 667 });
    await page.getByRole('button', { name: /^Filters/ }).click();
    await expect(page.getByRole('link', { name: 'Clear filters' })).toBeInViewport({ ratio: 1 });
    await none.getByRole('link', { name: 'Search without filters' }).click();
    await expect(results(page)).toContainText('Lantern Moth Barrel Proof');
    await expect(page.getByRole('button', { name: /^Filters/ })).toBeFocused();
});

test('story 1.1: the search returns to the tab it started from', async ({ page }) => {
    await openDemoStash(page);
    await page.getByRole('link', { name: /^Wishlist/ }).click();
    await expect(page).toHaveURL(/tab=wishlist$/);
    await search(page).fill('moth');
    await expect(page.getByTestId('shelf-result')).toHaveCount(1);
    await search(page).fill('');
    await expect(page.getByRole('link', { name: /^Wishlist/ })).toHaveAttribute('aria-current', 'page');
});

test('story 1.1: an empty shelf has nothing to search', async ({ page }) => {
    await signUpNew(page);
    await page.goto('/shelf');
    await expect(page.getByTestId('shelf-empty')).toBeVisible();
    await expect(page.getByRole('searchbox')).toHaveCount(0);
    await openBourbon(page, 'Velvet Plough Bonded');
    await addBottles(page);
    await page.goto('/shelf');
    await expect(search(page)).toBeVisible();
});

test('story 1.1: searching is accessible in light and dark, and fits the narrowest phone', async ({ page }) => {
    const errors = collectConsoleErrors(page);
    await openDemoStash(page);
    await page.setViewportSize({ width: 320, height: 640 });
    for (const colorScheme of ['light', 'dark'] as const) {
        await page.emulateMedia({ colorScheme });
        for (const path of ['/shelf?q=e', '/shelf?q=zzz']) {
            await page.goto(path);
            await expectNoSidewaysScroll(page);
            await expectAccessible(page, errors);
        }
    }
});
