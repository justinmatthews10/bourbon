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

const DAY = 24 * 60 * 60 * 1000;

test('story 7.5: the median, the ranges and the bottle open the longest', async ({ page, hasTouch }) => {
    const errors = collectConsoleErrors(page);
    await openDemoStats(page);
    const card = part(page, 'bottle-life');
    await expect(card.getByTestId('summary-line')).toHaveText(
        '68 days from opening to finishing, for a typical bottle of yours',
    );
    await expect(card.getByTestId('note')).toHaveText('Not counted: 1 finished bottle without an opened date.');

    expect(await markNames(card)).toEqual([
        'Under 1 month (under 30 days): 1 bottle',
        '1–3 months (30–89 days): 2 bottles',
        '3–6 months (90–179 days): 1 bottle',
        '6–12 months (180–364 days): 1 bottle',
        '12 months or more (365 days or more): 1 bottle',
    ]);
    // No range stands out.
    await expect(card.locator('[data-testid=bar].bg-primary')).toHaveCount(5);

    await expectTooltipsByKeyboard(page, card);
    if (hasTouch) await expectTooltipsByTouch(card);

    expect(await tableRows(card)).toEqual([
        ['Under 1 month (under 30 days)', '1'],
        ['1–3 months (30–89 days)', '2'],
        ['3–6 months (90–179 days)', '1'],
        ['6–12 months (180–364 days)', '1'],
        ['12 months or more (365 days or more)', '1'],
    ]);
    for (const colorScheme of ['light', 'dark'] as const) {
        await page.emulateMedia({ colorScheme });
        await expectAccessible(page, errors);
    }
    await page.setViewportSize({ width: 320, height: 640 });
    await expectNoSidewaysScroll(page);

    const longest = card.getByTestId('longest-open');
    const [, opened, days] = (await longest.innerText()).match(
        /^Open the longest: Cedar Wren, since (\w+ \d+, \d{4}) \((\d+) days\)\.$/,
    )!;
    const today = new Date().toISOString().slice(0, 10);
    expect(Number(days)).toBe((Date.parse(today) - Date.parse(`${opened} UTC`)) / DAY);
    await longest.getByRole('link', { name: 'Cedar Wren' }).click();
    await expect(page.getByRole('heading', { level: 1, name: 'Cedar Wren' })).toBeVisible();
});

test('story 7.5: the bottle open the longest also shows while there is too little for a chart', async ({ page }) => {
    const errors = collectConsoleErrors(page);
    await signUpNew(page);
    await openBourbon(page, 'Velvet Plough Bonded');
    await addBottles(page, 2);
    const bottles = page.getByTestId('bottle');
    // Finished without ever being opened, such as a gift.
    await bottles
        .first()
        .getByRole('button', { name: /^Finish this/ })
        .click();
    await expect(page.getByTestId('status')).toContainText('finished');
    await page
        .getByRole('button', { name: /^Open this/ })
        .first()
        .click();
    await expect(page.getByTestId('status')).toContainText('opened');

    await page.goto('/analytics');
    const card = part(page, 'bottle-life');
    await expect(card.getByTestId('empty')).toHaveText('Finish 3 bottles to see how long yours last.');
    await expect(card.getByTestId('note')).toHaveText('Not counted: 1 finished bottle without an opened date.');
    await expect(card.getByTestId('longest-open')).toHaveText(
        /^Open the longest: Velvet Plough Bonded, since \w+ \d+, \d{4} \([01] days?\)\.$/,
    );
    await expect(card.getByRole('listbox')).toHaveCount(0);
    await expectAccessible(page, errors);
});
