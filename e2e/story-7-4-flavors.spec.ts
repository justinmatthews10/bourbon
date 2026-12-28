import { expect, test } from '@playwright/test';

import {
    expectTooltipsByKeyboard,
    expectTooltipsByTouch,
    markNames,
    openDemoStats,
    part,
    tableRows,
} from './analytics-support';
import {
    collectConsoleErrors,
    expectAccessible,
    expectNoSidewaysScroll,
    openBourbon,
    rate,
    signUpNew,
} from './support';

// docs/tech/analytics-expected.md
const expected = [
    ['Caramel', '57%', '4 of 7 tastings'],
    ['Honey', '29%', '2 of 7 tastings'],
    ['Oak', '29%', '2 of 7 tastings'],
    ['Vanilla', '29%', '2 of 7 tastings'],
    ['Apple', '14%', '1 of 7 tastings'],
    ['Cherry', '14%', '1 of 7 tastings'],
    ['Leather', '14%', '1 of 7 tastings'],
    ['Nuts', '14%', '1 of 7 tastings'],
];

test('story_7_4: the flavors of my favorites, as bars, in words and as a table', async ({ page, hasTouch }) => {
    const errors = collectConsoleErrors(page);
    await openDemoStats(page);
    const card = part(page, 'flavors');

    await expect(card.getByRole('heading')).toHaveText('What you love tastes like');
    await expect(card.getByTestId('summary-line')).toHaveText(
        'Caramel is in 57% of the tastings you rated 4 stars or more.',
    );
    await expect(card.getByTestId('note')).toHaveText('6 of 7 top-rated tastings have tags.');
    expect(await markNames(card)).toEqual(expected.map(([name, share, of]) => `${name}: ${share}, ${of}`));
    const widths = await card
        .getByTestId('bar')
        .evaluateAll((bars) => bars.map((bar) => bar.getBoundingClientRect().width));
    expect(widths[1] / widths[0]).toBeCloseTo(2 / 4, 1);
    expect(widths[7] / widths[0]).toBeCloseTo(1 / 4, 1);

    await expectTooltipsByKeyboard(page, card);
    if (hasTouch) await expectTooltipsByTouch(card);
    expect(await tableRows(card)).toEqual(expected);

    for (const colorScheme of ['light', 'dark'] as const) {
        await page.emulateMedia({ colorScheme });
        await expectAccessible(page, errors);
    }
    await page.setViewportSize({ width: 320, height: 640 });
    await expectNoSidewaysScroll(page);
});

test('story_7_4: too few favorites with tags, and the note says why', async ({ page }) => {
    await signUpNew(page);
    await openBourbon(page, 'Lantern Moth Barrel Proof');
    await rate(page, 4);
    await page.goto('/analytics');
    const card = part(page, 'flavors');
    await expect(card.getByTestId('empty')).toHaveText(
        'Rate 3 bourbons 4 stars or more and add flavor tags to see what you love.',
    );
    await expect(card.getByTestId('note')).toHaveText('0 of 1 top-rated tastings have tags.');
});
