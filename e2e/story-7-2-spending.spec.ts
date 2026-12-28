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

// Oldest first: what the demo person spent in the 12 months up to this one, and on how many bottles.
const spent = [
    ['$0', 0],
    ['$50', 2],
    ['$110', 1],
    ['$0', 0],
    ['$100', 2],
    ['$35', 2],
    ['$50', 1],
    ['$0', 0],
    ['$120', 2],
    ['$0', 0],
    ['$20', 1],
    ['$0', 0],
] as const;

/** The first day of the month so many months ago, by the server's clock. */
function monthsAgo(months: number) {
    const now = new Date();

    return new Date(Date.UTC(now.getUTCFullYear(), now.getUTCMonth() - months));
}

const write = (day: Date, format: Intl.DateTimeFormatOptions) =>
    day.toLocaleDateString('en-US', { ...format, timeZone: 'UTC' });

test('story_7_2: what was spent in each of the last 12 months', async ({ page, hasTouch }) => {
    const errors = collectConsoleErrors(page);
    await openDemoStats(page);
    const card = part(page, 'spending');
    const months = spent.map((_, place) => monthsAgo(11 - place));
    const names = months.map((month) => write(month, { month: 'long', year: 'numeric' }));

    await expect(card.getByTestId('summary-line')).toHaveText(
        `You spent the most in ${write(months[8], { month: 'long' })} ($120).`,
    );
    await expect(card.getByTestId('note')).toHaveText('Not counted: 5 bottles without a price or a purchase date.');
    expect(await markNames(card)).toEqual(
        spent.map(([money, bottles], place) => {
            return `${names[place]}: ${money}, ${bottles} ${bottles === 1 ? 'bottle' : 'bottles'}`;
        }),
    );

    // Only the highest month stands out: it has the one label, and the one bar in another color.
    const marks = card.getByRole('option');
    await expect(card.getByRole('listbox').getByText('$')).toHaveText(['$120']);
    await expect(marks.nth(8).locator('..')).toHaveText(`$120${write(months[8], { month: 'short' })}`);
    const colors = await card
        .getByTestId('bar')
        .evaluateAll((bars) => bars.map((bar) => getComputedStyle(bar).backgroundColor));
    expect(colors).toHaveLength(7);
    expect(colors.filter((color) => color === colors[5])).toHaveLength(1);
    expect(new Set(colors).size).toBe(2);

    await expectTooltipsByKeyboard(page, card);
    if (hasTouch) await expectTooltipsByTouch(card);
    expect(await tableRows(card)).toEqual(
        spent.map(([money, bottles], place) => [names[place], money, String(bottles)]),
    );

    for (const colorScheme of ['light', 'dark'] as const) {
        await page.emulateMedia({ colorScheme });
        await expectAccessible(page, errors);
    }
    await page.setViewportSize({ width: 320, height: 640 });
    await expectNoSidewaysScroll(page);
});

test('story_7_2: too little to draw says what to add, and which bottle does not count', async ({ page }) => {
    await signUpNew(page);
    await openBourbon(page, 'Tin Rooster');
    await addBottles(page);
    await page.goto('/analytics');

    const card = part(page, 'spending');
    await expect(card.getByTestId('empty')).toHaveText('Add prices and purchase dates to see your spending over time.');
    await expect(card.getByTestId('note')).toHaveText('Not counted: 1 bottle without a price or a purchase date.');
    await expect(card.getByRole('listbox')).toHaveCount(0);
});

test('story_7_2: two months of gifts are months of spending nothing', async ({ page }) => {
    await signUpNew(page);
    for (const months of [1, 3]) {
        await openBourbon(page, 'Tin Rooster');
        await page.getByRole('link', { name: /^(Add bottle|Found it)$/ }).click();
        await page.getByRole('button', { name: /^Add (release|price)/ }).click();
        await page.getByLabel('Price you paid, in dollars').fill('0');
        await page.locator('[name=purchase_date]').fill(monthsAgo(months).toISOString().slice(0, 10));
        await page.getByTestId('add-submit').click();
        await expect(page.getByTestId('status')).toContainText('Added');
    }
    await page.goto('/analytics');

    const card = part(page, 'spending');
    await expect(card.getByTestId('summary-line')).toHaveText('You spent nothing in the last 12 months.');
    await expect(card.getByRole('option')).toHaveCount(12);
    await expect(card.getByRole('option').getByText('$')).toHaveCount(0);
    await expect(card.getByTestId('bar')).toHaveCount(0);
    await expect(card.getByTestId('note')).toHaveCount(0);
});
