import { expect, test, type Page } from '@playwright/test';

import {
    expectTooltipsByKeyboard,
    expectTooltipsByTouch,
    markNames,
    openDemoStats,
    part,
    tableRows,
} from './analytics-support';
import {
    addBottles,
    collectConsoleErrors,
    expectAccessible,
    expectNoSidewaysScroll,
    openBourbon,
    rate,
    signUpNew,
} from './support';

const bars = (page: Page, color: 'primary' | 'chart-context') =>
    part(page, 'proof').locator(`[data-testid=bar].bg-${color}`);

test('story 7.6: bottles by proof, with the best-rated range standing out', async ({ page, hasTouch }) => {
    const errors = collectConsoleErrors(page);
    await openDemoStats(page);
    const card = part(page, 'proof');
    const summary = card.getByTestId('summary-line');
    await expect(summary).toHaveText('Your best-rated range: 100–109 proof (4.3★ stars).');
    // One of the two is for the eyes, the other for a screen reader.
    await expect(summary.locator('[aria-hidden=true]')).toHaveText('★');
    await expect(summary.locator('.sr-only')).toHaveText('stars');

    expect(await markNames(card)).toEqual([
        'Under 90 proof: 0 bottles',
        '90–99 proof: 3 bottles',
        '100–109 proof: 3 bottles',
        '110–119 proof: 1 bottle',
        '120–129 proof: 3 bottles',
        '130+ proof: 0 bottles',
    ]);
    await expect(card.getByRole('option').nth(2).locator('..').locator('.bg-primary')).toHaveCount(1);
    await expect(bars(page, 'primary')).toHaveCount(1);
    await expect(bars(page, 'chart-context')).toHaveCount(3);

    await expectTooltipsByKeyboard(page, card);
    if (hasTouch) await expectTooltipsByTouch(card);

    expect(await tableRows(card)).toEqual([
        ['Under 90 proof', '0'],
        ['90–99 proof', '3'],
        ['100–109 proof', '3'],
        ['110–119 proof', '1'],
        ['120–129 proof', '3'],
        ['130+ proof', '0'],
    ]);
    for (const colorScheme of ['light', 'dark'] as const) {
        await page.emulateMedia({ colorScheme });
        await expectAccessible(page, errors);
    }
    await page.setViewportSize({ width: 320, height: 640 });
    await expectNoSidewaysScroll(page);
});

test('story 7.6: without a best-rated range, or with one that is not on the shelf, no column stands out', async ({
    page,
}) => {
    await signUpNew(page);
    await openBourbon(page, 'Velvet Plough Bonded');
    await addBottles(page, 4);
    await page.goto('/analytics');
    const card = part(page, 'proof');
    const summary = card.getByTestId('summary-line');
    await expect(card.getByTestId('empty')).toHaveText('Add 5 bottles to see your proof spread.');

    await openBourbon(page, 'Velvet Plough Bonded');
    await addBottles(page);
    await page.goto('/analytics');
    await expect(summary).toHaveText('The 5 bottles in your stash are all 100–109 proof.');

    await openBourbon(page, 'Tin Rooster');
    await addBottles(page);
    await page.goto('/analytics');
    await expect(summary).toHaveText('The 6 bottles in your stash go from under 90 to 100–109 proof.');
    await expect(bars(page, 'primary')).toHaveCount(2);

    // 130.2 proof, and not on the shelf.
    await openBourbon(page, 'Crooked Ladder Top Rung');
    await rate(page, 4);
    await rate(page, 5);
    await page.goto('/analytics');
    await expect(summary).toHaveText('Your best-rated range: 130+ proof (4.5★ stars).');
    await expect(bars(page, 'primary')).toHaveCount(2);
    await expect(bars(page, 'chart-context')).toHaveCount(0);
});
