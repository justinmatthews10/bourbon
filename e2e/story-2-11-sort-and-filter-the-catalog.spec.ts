import { expect, test, type Page } from '@playwright/test';

import {
    collectConsoleErrors,
    expectAccessible,
    expectNoSidewaysScroll,
    logInAsDemo,
    openBourbon,
    signUpNew,
} from './support';

const MOTH = 'Lantern Moth Barrel Proof';

// Other tests approve whiskeys while this runs, so there can be more than the sample has.
const EPIC_WHEATED = /^\d+ whiskeys match: Wheated, Epic$/;

const results = (page: Page) => page.getByTestId('result');
const count = (page: Page) => page.getByTestId('result-count');
const search = (page: Page) => page.getByRole('searchbox');
const sort = (page: Page) => page.getByLabel('Sort');
const filtersButton = (page: Page) => page.getByRole('button', { name: /^Filters/ });
const panel = (page: Page) => page.getByRole('group', { name: 'Filters' });
const filter = (page: Page, label: string) => panel(page).getByLabel(label, { exact: true });

async function openCatalog(page: Page, address = '/catalog') {
    await logInAsDemo(page);
    await page.goto(address);
}

test('story_2_11_filters_combine_and_come_back', async ({ page }) => {
    const errors = collectConsoleErrors(page);
    await openCatalog(page);
    await expect(panel(page)).toBeHidden();
    await filtersButton(page).click();

    await filter(page, 'Style').selectOption('Wheated');
    await expect(count(page)).toHaveText(/^\d+ whiskeys match: Wheated$/);
    await filter(page, 'Rarity').selectOption('Epic');
    await expect(count(page)).toHaveText(EPIC_WHEATED);
    await expect(filtersButton(page)).toHaveText('Filters (2)');
    await filter(page, 'Proof').selectOption('110 to 119.9 proof');
    await expect(count(page)).toHaveText(/: Wheated, Epic, 110 to 119\.9 proof$/);
    await expect(results(page).filter({ hasText: MOTH })).toHaveCount(1);
    await expect(results(page).filter({ hasText: 'Marble Goose' })).toHaveCount(0);
    await expect(page).toHaveURL(/\/catalog\?style=wheated&rarity=allocated&proof=110$/);

    // Each filter is a step for Back, and a bookmark shows the same.
    await page.goBack();
    await expect(results(page).filter({ hasText: 'Marble Goose 12 Year' })).toHaveCount(1);
    await page.reload();
    await expect(count(page)).toHaveText(EPIC_WHEATED);

    await page.getByRole('link', { name: 'Clear filters' }).click();
    await expect(count(page)).toHaveText(/^\d+ whiskeys, by name$/);
    await expect(filtersButton(page)).toBeFocused();
    await expect(filtersButton(page)).toHaveText('Filters');
    expect(errors).toEqual([]);
});

test('story_2_11_sorts_the_whole_catalog', async ({ page }) => {
    await openCatalog(page, '/catalog?page=2');
    await sort(page).selectOption('Proof, highest first');
    await expect(count(page)).toHaveText(/, highest proof first$/);
    await expect(page).toHaveURL(/\/catalog\?sort=proof$/);
    await expect(results(page).first()).toContainText('Crooked Ladder Top Rung');

    const pages = page.getByRole('navigation', { name: 'Pages of results' });
    await pages.getByRole('link', { name: 'Next' }).click();
    await expect(pages).toContainText(/Page 2 of/);
    await expect(sort(page).locator('option:checked')).toHaveText('Proof, highest first');
    await sort(page).selectOption('Name A–Z');
    await expect(page).toHaveURL(/\/catalog$/);
});

test('story_2_11_a_new_search_starts_with_the_best_match', async ({ page }) => {
    await openCatalog(page, '/catalog?sort=age');
    await search(page).fill('marble goose');
    await expect(count(page)).toHaveText('3 whiskeys match "marble goose"');
    await expect(sort(page).locator('option:checked')).toHaveText('Best match');

    await sort(page).selectOption('Age, oldest first');
    await expect(results(page).first()).toContainText('Marble Goose Last Winter');
    // The next words are part of the same search.
    await search(page).fill('marble goose w');
    await expect(page).toHaveURL(/q=marble\+goose\+w&sort=age$/);
});

test('story_2_11_a_filter_right_after_typing_keeps_what_was_typed', async ({ page }) => {
    await openCatalog(page);
    await filtersButton(page).click();
    await search(page).fill('paper heron');
    await filter(page, 'Rarity').selectOption('Rare');
    await expect(count(page)).toHaveText('1 whiskey matches "paper heron": Rare');
    await expect(search(page)).toHaveValue('paper heron');
});

test('story_2_11_a_choice_while_another_loads_keeps_both', async ({ page }) => {
    await openCatalog(page);
    await filtersButton(page).click();
    let answer = () => {};
    const answers = new Promise<void>((resolve) => (answer = resolve));
    await page.route(/\/catalog\?style=wheated$/, async (route) => {
        await answers;
        await route.continue().catch(() => {});
    });
    await filter(page, 'Style').selectOption('Wheated');
    await filter(page, 'Rarity').selectOption('Epic');
    await expect(count(page)).toHaveText(EPIC_WHEATED);
    answer();
    await sort(page).selectOption('Age, oldest first');
    await expect(page).toHaveURL(/style=wheated&rarity=allocated&sort=age$/);
});

test('story_2_11_what_is_in_my_stash', async ({ page }) => {
    await signUpNew(page);
    await openBourbon(page, MOTH);
    await page.getByRole('button', { name: 'Add to wishlist' }).click();
    await expect(page.getByTestId('shelf-state')).toHaveText('On your wishlist');

    await page.goto('/catalog');
    await filtersButton(page).click();
    await filter(page, 'My stash').selectOption('In my stash');
    await expect(results(page)).toHaveCount(1);
    await expect(results(page)).toContainText(MOTH);
    await page.goto(`/catalog?q=${encodeURIComponent(MOTH)}&on_shelf=no`);
    await expect(count(page)).toHaveText(`Nothing in the catalog matches "${MOTH}": not in my stash.`);
});

test('story_2_11_nothing_found_offers_the_way_out', async ({ page }) => {
    await openCatalog(page, '/catalog?q=paper+heron&kind=irish&rate=true');
    const empty = page.getByTestId('no-results');
    await expect(empty.getByRole('link')).toHaveText(['Search without filters', 'Add this whiskey']);
    await empty.getByRole('link', { name: 'Search without filters' }).click();
    await expect(results(page)).toHaveCount(4);
    await expect(filtersButton(page)).toBeFocused();
    // Still there to rate one.
    await expect(page.getByRole('link', { name: 'Rate Paper Heron Small Batch' })).toBeVisible();

    await page.goto('/catalog?kind=japanese&rarity=discontinued');
    await expect(count(page)).toHaveText('Nothing in the catalog matches: Japanese, Legendary.');
    await empty.getByRole('link', { name: 'Show all whiskeys' }).click();
    await expect(results(page)).toHaveCount(20);
});

test('story_2_11_is_accessible_and_fits_the_narrowest_phone', async ({ page }) => {
    const errors = collectConsoleErrors(page);
    await openCatalog(page);
    for (const colorScheme of ['light', 'dark'] as const) {
        await page.emulateMedia({ colorScheme });
        await page.goto('/catalog?kind=bourbon&style=bottled_in_bond&price=$$&proof=100&on_shelf=no&rarity=wide');
        await filtersButton(page).click();
        await expectAccessible(page, errors);
        await page.goto('/catalog?kind=japanese&rarity=discontinued');
        await expectAccessible(page, errors);
    }

    await page.setViewportSize({ width: 320, height: 640 });
    await page.goto('/catalog?q=heron&sort=age');
    await filtersButton(page).focus();
    await page.keyboard.press('Enter');
    await expect(panel(page)).toBeVisible();
    await page.keyboard.press('Tab');
    await expect(sort(page)).toBeFocused();
    await expectNoSidewaysScroll(page);
});

test('story_2_11_regression_turning_the_page_while_a_choice_loads_keeps_it', async ({ page }) => {
    await openCatalog(page);
    const next = page.getByRole('navigation', { name: 'Pages of results' }).getByRole('link', { name: 'Next' });
    // Never answered: only the tap on Next can bring what was chosen.
    let held = false;
    await page.route(/\/catalog\?sort=proof$/, async (route) => {
        if (held) return route.continue();
        held = true;
    });
    await sort(page).selectOption('Proof, highest first');
    await expect(next).toHaveAttribute('href', '/catalog?sort=proof');
    await next.click();
    // The first page of the new order, not the second.
    await expect(count(page)).toHaveText(/, highest proof first$/);
    await expect(results(page).first()).toContainText('Crooked Ladder Top Rung');
});

test('story_2_11_regression_erasing_a_letter_keeps_the_order', async ({ page }) => {
    await openCatalog(page, '/catalog?sort=age');
    // The pause after typing ends only when the test says so, however slow the computer is.
    await page.clock.install();
    await page.clock.pauseAt(Date.now() + 60_000);
    await search(page).pressSequentially('m');
    await search(page).press('Backspace');
    const answered = page.waitForResponse(/\/catalog/);
    await page.clock.runFor(300);
    await answered;
    await page.clock.resume();
    await expect(page).toHaveURL(/\/catalog\?sort=age$/);
    await expect(sort(page).locator('option:checked')).toHaveText('Age, oldest first');

    // Without a letter or digit it's no search either.
    const again = page.waitForResponse(/\/catalog/);
    await search(page).fill('?!');
    await again;
    await expect(page).toHaveURL(/\/catalog\?sort=age$/);
    await expect(sort(page).locator('option:checked')).toHaveText('Age, oldest first');
});

test('story_2_11_adding_from_the_stash_goes_on_through_every_choice', async ({ page }) => {
    await openCatalog(page, '/catalog?add=wishlist');
    await filtersButton(page).click();
    await filter(page, 'Style').selectOption('Wheated');
    await sort(page).selectOption('Age, oldest first');
    await search(page).fill('marble');
    await expect(count(page)).toHaveText('3 whiskeys match "marble": Wheated');
    await expect(page.getByRole('heading', { level: 1 })).toHaveText('Add to your wishlist');
    await expect(page).toHaveURL(/add=wishlist/);
});
