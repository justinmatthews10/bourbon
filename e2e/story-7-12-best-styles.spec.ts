import { expect, test } from '@playwright/test';

import {
    expectTooltipsByKeyboard,
    expectTooltipsByTouch,
    markNames,
    openDemoStats,
    part,
    tableRows,
} from './analytics-support';
import { collectConsoleErrors, expectAccessible, expectNoSidewaysScroll } from './support';

test('story_7_12: styles by average stars, on a scale of 5', async ({ page, hasTouch }) => {
    const errors = collectConsoleErrors(page);
    await openDemoStats(page);
    const card = part(page, 'best-styles');
    await expect(card.getByTestId('summary-line')).toHaveText('You rate Wheated best: 4.5 stars, from 2 whiskeys.');
    await expect(card.getByTestId('note')).toHaveText('Not counted: 1 rated whiskey without a style.');
    expect(await markNames(card)).toEqual([
        'Wheated: 4.5 stars, from 2 whiskeys',
        'Bourbon: 3.9 stars, from 5 whiskeys',
    ]);
    const widths = await card
        .getByTestId('bar')
        .evaluateAll((bars) => bars.map((bar) => (bar as HTMLElement).style.width));
    expect(widths).toEqual(['90%', '78%']);

    await expectTooltipsByKeyboard(page, card);
    if (hasTouch) await expectTooltipsByTouch(card);
    expect(await tableRows(card)).toEqual([
        ['Wheated', '4.5', '2'],
        ['Bourbon', '3.9', '5'],
    ]);
    for (const colorScheme of ['light', 'dark'] as const) {
        await page.emulateMedia({ colorScheme });
        await expectAccessible(page, errors);
    }
    await page.setViewportSize({ width: 320, height: 640 });
    await expectNoSidewaysScroll(page);
});
