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

test('story_7_11: the bottles on the shelf by rarity, in one color', async ({ page, hasTouch }) => {
    const errors = collectConsoleErrors(page);
    await openDemoStats(page);
    const card = part(page, 'rarity-mix');
    await expect(card.getByTestId('summary-line')).toHaveText(
        'Your most common rarities are Rare and Epic, with 3 bottles each.',
    );
    await expect(card.getByTestId('note')).toHaveText('Not counted: 1 bottle of a whiskey without a rarity.');
    expect(await markNames(card)).toEqual([
        'Common: 1 bottle',
        'Uncommon: 2 bottles',
        'Rare: 3 bottles',
        'Epic: 3 bottles',
        'Legendary: 0 bottles',
    ]);
    await expect(card.getByText('◆◆◆◆◆', { exact: true })).toBeVisible();
    // A real zero has no bar.
    await expect(card.getByTestId('bar')).toHaveCount(4);
    await expect(card.locator('[data-testid=bar].bg-primary')).toHaveCount(4);

    await expectTooltipsByKeyboard(page, card);
    if (hasTouch) await expectTooltipsByTouch(card);
    expect(await tableRows(card)).toEqual([
        ['Common', '1'],
        ['Uncommon', '2'],
        ['Rare', '3'],
        ['Epic', '3'],
        ['Legendary', '0'],
    ]);
    for (const colorScheme of ['light', 'dark'] as const) {
        await page.emulateMedia({ colorScheme });
        await expectAccessible(page, errors);
    }
    await page.setViewportSize({ width: 320, height: 640 });
    await expectNoSidewaysScroll(page);
});
