import { expect, test } from '@playwright/test';

import { openDemoStats, part } from './analytics-support';
import {
    addBottles,
    collectConsoleErrors,
    expectAccessible,
    expectNoSidewaysScroll,
    openBourbon,
    rate,
    signUpNew,
} from './support';

test('story_7_8: loved whiskeys that are running low, each with its page', async ({ page }) => {
    const errors = collectConsoleErrors(page);
    await openDemoStats(page);
    const card = part(page, 'buy-again');
    await expect(card.getByTestId('summary-line')).toHaveText(
        '2 whiskeys you rate 4 stars or more are down to one bottle or none.',
    );
    const rows = card.getByTestId('whiskey');
    await expect(rows.getByRole('link')).toHaveText(['Dusty Compass', 'Hollow Thimble']);
    await expect(rows.getByTestId('left')).toHaveText(['1 left · Last paid $55', 'Not in your stash']);
    await expect(rows.first()).toContainText('Your average: 4.5 of 5 stars');
    await expect(rows.nth(1)).toContainText('Your average: 4 of 5 stars');
    await expect(rows.getByTestId('rarity')).toHaveText(['Rare ◆◆◆', 'Uncommon ◆◆']);
    await expect(card.getByTestId('note')).toHaveCount(0);

    for (const colorScheme of ['light', 'dark'] as const) {
        await page.emulateMedia({ colorScheme });
        await expectAccessible(page, errors);
    }
    await page.setViewportSize({ width: 320, height: 640 });
    await expectNoSidewaysScroll(page);
    await rows.first().getByRole('link').click();
    await expect(page.getByRole('heading', { level: 1, name: 'Dusty Compass' })).toBeVisible();
});

test('story_7_8: a second bottle takes a whiskey off the list', async ({ page }) => {
    await signUpNew(page);
    await openBourbon(page, 'Tin Rooster');
    await addBottles(page);
    await rate(page, 4);
    await page.goto('/analytics');
    const card = part(page, 'buy-again');
    await expect(card.getByTestId('left')).toHaveText('1 left');
    await expect(card.getByTestId('summary-line')).toHaveText(
        '1 whiskey you rate 4 stars or more is down to one bottle or none.',
    );

    await openBourbon(page, 'Tin Rooster');
    await addBottles(page);
    await page.goto('/analytics');
    await expect(card.getByTestId('empty')).toBeVisible();
});

test('story_7_8: it says when there are more than fit', async ({ page }) => {
    await signUpNew(page);
    await page.route('**/analytics', async (route) => {
        const response = await route.fetch();
        const body = await response.json();
        const ids = Array.from({ length: 10 }, (_, id) => id + 1);
        body.props.buy_again = {
            whiskeys: ids.map((id) => ({ id, stars: '4.3', on_shelf: 0, had_bottle: true, last_paid: '1234.50' })),
            total: 14,
        };
        body.props.whiskeys = Object.fromEntries(
            ids.map((id) => [
                id,
                { id, name: `${'Unbroken'.repeat(9)} ${id}`, brand: 'Zinc', styles: [], availability: null },
            ]),
        );
        await route.fulfill({ response, json: body });
    });
    await page.setViewportSize({ width: 320, height: 640 });
    await page.getByRole('link', { name: 'Stats', exact: true }).click();
    const card = part(page, 'buy-again');
    await expect(card.getByTestId('note')).toHaveText('Showing 10 of 14 whiskeys.');
    await expect(card.getByTestId('left').first()).toHaveText('None left · Last paid $1,234.50');
    await expectNoSidewaysScroll(page);
});
