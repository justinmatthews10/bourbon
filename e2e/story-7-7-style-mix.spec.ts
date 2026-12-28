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
    suggest,
} from './support';

// Styles with the same number are in order by the name people see.
const styles = [
    ['Bourbon', 9],
    ['Wheated', 4],
    ['Bottled-in-bond', 2],
    ['Cask strength', 2],
    ['High-rye', 2],
    ['Small batch', 2],
    ['Single barrel', 1],
] as const;

test('story_7_7: the bottles on the shelf by style', async ({ page, hasTouch }) => {
    const errors = collectConsoleErrors(page);
    await openDemoStats(page);
    const card = part(page, 'style-mix');

    await expect(card.getByTestId('summary-line')).toHaveText('Your most common style is Bourbon, with 9 bottles.');
    await expect(card.getByTestId('note')).toHaveText(
        'These add up to more than the 9 bottles counted, because a bottle with several styles counts once in each.' +
            'Not counted: 1 bottle of a whiskey without a style.',
    );
    expect(await markNames(card)).toEqual(
        styles.map(([name, bottles]) => `${name}: ${bottles} ${bottles === 1 ? 'bottle' : 'bottles'}`),
    );

    await expectTooltipsByKeyboard(page, card);
    if (hasTouch) await expectTooltipsByTouch(card);
    expect(await tableRows(card)).toEqual(styles.map(([name, bottles]) => [name, String(bottles)]));

    for (const colorScheme of ['light', 'dark'] as const) {
        await page.emulateMedia({ colorScheme });
        await expectAccessible(page, errors);
    }
    await page.setViewportSize({ width: 320, height: 640 });
    await expectNoSidewaysScroll(page);
});

test('story_7_7: two bottles are too few, and three of one style need no note', async ({ page }) => {
    await signUpNew(page);
    await openBourbon(page, 'Hollow Drum');
    await addBottles(page, 2);
    await page.goto('/analytics');
    const card = part(page, 'style-mix');
    await expect(card.getByTestId('empty')).toHaveText('Add 3 bottles to see your style mix.');
    await expect(card.getByTestId('note')).toHaveCount(0);

    await openBourbon(page, 'Hollow Drum');
    await addBottles(page);
    await page.goto('/analytics');
    await expect(card.getByTestId('summary-line')).toHaveText('Your most common style is Bourbon, with 3 bottles.');
    await expect(card.getByTestId('note')).toHaveCount(0);
});

test('story_7_7: styles with the same number are named together', async ({ page }) => {
    await signUpNew(page);
    const card = part(page, 'style-mix');
    await openBourbon(page, 'Velvet Plough Bonded');
    await addBottles(page, 3);
    await page.goto('/analytics');
    await expect(card.getByTestId('summary-line')).toHaveText(
        'Your most common styles are Bottled-in-bond and Wheated, with 3 bottles each.',
    );
    await expect(card.getByTestId('note')).toHaveText(
        'These add up to more than the 3 bottles counted, because a bottle with several styles counts once in each.',
    );

    await openBourbon(page, 'Crooked Ladder Top Rung');
    await addBottles(page, 3);
    await page.goto('/analytics');
    await expect(card.getByTestId('summary-line')).toHaveText('5 styles are tied for the most, with 3 bottles each.');
});

test('story_7_7: bottles of a whiskey without a style are in the note', async ({ page }) => {
    await signUpNew(page);
    await suggest(page, `Zinc Heron ${crypto.randomUUID()}`);
    await addBottles(page, 3);
    await page.goto('/analytics');

    const card = part(page, 'style-mix');
    await expect(card.getByTestId('empty')).toHaveText('Add 3 bottles to see your style mix.');
    await expect(card.getByTestId('note')).toHaveText('Not counted: 3 bottles of a whiskey without a style.');
});
