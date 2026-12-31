import { expect, test } from '@playwright/test';

import { openDemoStats, part, parts } from './analytics-support';
import {
    addBottles,
    collectConsoleErrors,
    expectAccessible,
    expectNoSidewaysScroll,
    logInAsDemo,
    openBourbon,
    signUpNew,
} from './support';

test('stats: a place in the navigation, and what to add while there is nothing', async ({ page }) => {
    const errors = collectConsoleErrors(page);
    await signUpNew(page);
    const nav = page.getByRole('navigation', { name: 'Main' });
    await expect(nav.getByRole('link')).toHaveText(['Stash', 'Catalog', 'Friends', 'Stats', 'For you']);
    await nav.getByRole('link', { name: 'Stats', exact: true }).click();

    await expect(page).toHaveURL(/\/analytics$/);
    await expect(page.getByRole('heading', { level: 1 })).toHaveText('Your stats');
    await expect(nav.locator('[aria-current]')).toHaveText('Stats');
    await expect(page.getByTestId('empty')).toHaveText([
        'Add a bottle to see your collection summary.',
        "Whiskeys you rate 4 stars or more show up here when you're running low.",
        "Add a bottle to see what you haven't tried.",
        'Add 3 bottles to see your top distilleries.',
        'Add 3 bottles to see your style mix.',
        'Rate a few more whiskeys to see which styles you like best.',
        'Add 3 bottles to see your rarity mix.',
        'Rate and price 5 bourbons to see whether price matches your taste.',
        'Rate 3 bourbons 4 stars or more and add flavor tags to see what you love.',
        'Add 5 bottles to see your proof spread.',
    ]);
    for (const colorScheme of ['light', 'dark'] as const) {
        await page.emulateMedia({ colorScheme });
        await expectAccessible(page, errors);
    }

    await page.getByRole('link', { name: 'Browse the catalog' }).click();
    await expect(page.getByRole('heading', { level: 1, name: 'Catalog' })).toBeVisible();
});

test('stats: its parts are in order', async ({ page }) => {
    await openDemoStats(page);
    const shown = await page
        .getByRole('main')
        .locator('section')
        .evaluateAll((all) => all.map((one) => (one as HTMLElement).dataset.testid));
    expect(shown).toEqual(parts);
});

test('stats: two charts beside each other on a wide screen, one on a smaller one', async ({ page }) => {
    await openDemoStats(page);
    const places = async () => {
        const [first, second] = [part(page, parts[1]), part(page, parts[2])];

        return [(await first.boundingBox())!, (await second.boundingBox())!];
    };

    await page.setViewportSize({ width: 1024, height: 800 });
    let [first, second] = await places();
    expect(second.x).toBeGreaterThan(first.x + first.width);
    expect(second.y).toBe(first.y);
    await expectNoSidewaysScroll(page);

    await page.setViewportSize({ width: 1023, height: 800 });
    [first, second] = await places();
    expect(second.x).toBe(first.x);
    expect(second.y).toBeGreaterThan(first.y + first.height);

    await page.setViewportSize({ width: 320, height: 640 });
    await expectNoSidewaysScroll(page);
});

// decisions.md J: what someone paid and what a store asks, never what a bottle would bring. "Own value" is theirs to say.
test('story_7_page_words: nothing on the page is about what a bottle would sell for', async ({ page }) => {
    const words = async () => {
        const main = page.getByRole('main');
        const names = await main
            .locator('[aria-label]')
            .evaluateAll((all) => all.map((one) => one.getAttribute('aria-label')).join(' '));

        return `${await main.innerText()} ${names}`.toLowerCase();
    };
    const forbidden = /worth|market|resale|(?<!\bown )\bvalues?\b/;

    await openDemoStats(page);
    for (const summary of await page.getByText('Show as table').all()) await summary.click();
    expect(await words()).not.toMatch(forbidden);
    await page.getByTestId('logout').click();
    await expect(page.getByTestId('user-name')).toHaveCount(0);
    await logInAsDemo(page);
    await page.goto('/analytics');
    await expect(page.getByTestId('empty').first()).toBeVisible();
    expect(await words()).not.toMatch(forbidden);
});

test('stats: a bottle counts from the moment it is added', async ({ page }) => {
    await signUpNew(page);
    await openBourbon(page, 'Ninth Fence');
    await addBottles(page, 3);
    await page.getByRole('navigation', { name: 'Main' }).getByRole('link', { name: 'Stats', exact: true }).click();

    await expect(part(page, 'summary').getByTestId('bottles').getByTestId('figure')).toHaveText(
        '3 Sealed0 Open0 Finished',
    );
    await expect(part(page, 'summary').getByTestId('paid')).toContainText('No prices yet');
    await expect(part(page, 'style-mix').getByRole('option')).toHaveCount(1);
    await expect(part(page, 'proof').getByTestId('empty')).toBeVisible();
});
