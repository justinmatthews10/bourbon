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
    addBottles,
    collectConsoleErrors,
    expectAccessible,
    expectNoSidewaysScroll,
    openBourbon,
    signUpNew,
} from './support';

test('story_7_10: the bottles on the shelf by distillery', async ({ page, hasTouch }) => {
    const errors = collectConsoleErrors(page);
    await openDemoStats(page);
    const card = part(page, 'distilleries');
    await expect(card.getByTestId('summary-line')).toHaveText('Your top distillery is Quill Hollow, with 6 bottles.');
    await expect(card.getByTestId('note')).toHaveText(
        'Not ranked: bought in or undisclosed. The brand got the whiskey elsewhere, or keeps the maker to itself.',
    );
    expect(await markNames(card)).toEqual([
        'Quill Hollow: 6 bottles, your stars: 4.2',
        'Tern Rock: 3 bottles, your stars: 3.5',
        'Bought in or undisclosed: 1 bottle, your stars: 3.3',
    ]);

    await expectTooltipsByKeyboard(page, card);
    if (hasTouch) await expectTooltipsByTouch(card);
    expect(await tableRows(card)).toEqual([
        ['Quill Hollow', '6', '4.2'],
        ['Tern Rock', '3', '3.5'],
        ['Bought in or undisclosed', '1', '3.3'],
    ]);
    for (const colorScheme of ['light', 'dark'] as const) {
        await page.emulateMedia({ colorScheme });
        await expectAccessible(page, errors);
    }
    await page.setViewportSize({ width: 320, height: 640 });
    await expectNoSidewaysScroll(page);
});

test('story_7_10: nothing but bought in, then a distillery that is not rated', async ({ page }) => {
    await signUpNew(page);
    const card = part(page, 'distilleries');
    // The seeded catalog has one of these (database/seeders/catalog.rs).
    await openBourbon(page, 'Lantern Moth Barrel Proof');
    await addBottles(page, 3);
    await page.goto('/analytics');
    await expect(card.getByTestId('summary-line')).toHaveText(
        'Every bottle in your stash is bought in or undisclosed.',
    );
    expect(await markNames(card)).toEqual(['Bought in or undisclosed: 3 bottles, not rated']);
});
