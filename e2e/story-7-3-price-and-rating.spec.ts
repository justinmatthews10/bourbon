import { expect, test, type Locator, type Page } from '@playwright/test';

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
    logInAsDemo,
    openBourbon,
    rate,
    signUpNew,
} from './support';

// docs/tech/analytics-expected.md
const expected = [
    ['Ember Teacup', '$0', '2.5'],
    ['Fallow Kite', '$25', '3.5'],
    ['Gravel Moon', '$27.50', '3'],
    ['Amber Finch', '$35', '3.5'],
    ['Brass Kettledrum', '$55', '4.5'],
    ['Dusty Compass', '$55', '4.5'],
    ['Cedar Wren', '$80', '4.5'],
];

const card = (page: Page) => part(page, 'price-and-rating');

type Whiskey = [name: string, price: string, stars: string];

/** The page as someone with these whiskeys gets it. How the server picks the best buy is tested in tests/. */
async function openWith(page: Page, whiskeys: Whiskey[], bestBuy: number) {
    await logInAsDemo(page);
    await page.route('**/analytics', async (route) => {
        const response = await route.fetch();
        const body = await response.json();
        const chart = {
            whiskeys: whiskeys.map(([name, price, stars], id) => ({ id, name, price, stars })),
            best_buy: bestBuy,
        };
        body.props.price_and_rating = { chart, not_counted: 0 };
        await route.fulfill({ response, json: body });
    });
    await page.goto('/catalog');
    await page.getByRole('link', { name: 'Stats', exact: true }).click();
    await expect(card(page).getByRole('listbox')).toBeVisible();
}

async function expectInside(inner: Locator, outer: Locator) {
    const [box, around] = [(await inner.boundingBox())!, (await outer.boundingBox())!];
    expect(box.x).toBeGreaterThanOrEqual(around.x);
    expect(box.y).toBeGreaterThanOrEqual(around.y);
    expect(box.x + box.width).toBeLessThanOrEqual(around.x + around.width);
    expect(box.y + box.height).toBeLessThanOrEqual(around.y + around.height);
    expect(await inner.evaluate((element) => element.scrollWidth <= element.clientWidth)).toBe(true);
}

test('story_7_3: a dot for each whiskey, the best buy in words, and the same as a table', async ({
    page,
    hasTouch,
}) => {
    const errors = collectConsoleErrors(page);
    await openDemoStats(page);
    const chart = card(page);

    await expect(chart.getByTestId('summary-line')).toHaveText(
        "Your best buy is Fallow Kite: $25, 3.5 stars. That's the most stars in the cheaper half.",
    );
    await expect(chart.getByTestId('best-buy')).toContainText('Fallow Kite');
    await expect(chart.getByTestId('best-buy')).toContainText('$25, 3.5 stars');
    await expect(chart.getByTestId('note')).toHaveText('Not counted: 1 rated whiskey without a price.');
    // The two on the same spot are one mark with both names.
    expect(await markNames(chart)).toEqual([
        'Ember Teacup: $0, 2.5 stars',
        'Fallow Kite: $25, 3.5 stars',
        'Gravel Moon: $27.50, 3 stars',
        'Amber Finch: $35, 3.5 stars',
        'Brass Kettledrum and Dusty Compass: $55, 4.5 stars',
        'Cedar Wren: $80, 4.5 stars',
    ]);

    const colors = await chart
        .getByTestId('dot')
        .evaluateAll((dots) => dots.map((dot) => getComputedStyle(dot).backgroundColor));
    expect(colors.filter((color) => color === colors[1])).toHaveLength(1);
    expect(new Set(colors).size).toBe(2);

    await expectTooltipsByKeyboard(page, chart);
    if (hasTouch) await expectTooltipsByTouch(chart);
    expect(await tableRows(chart)).toEqual(expected);

    for (const colorScheme of ['light', 'dark'] as const) {
        await page.emulateMedia({ colorScheme });
        await expectAccessible(page, errors);
    }
    await page.setViewportSize({ width: 320, height: 640 });
    await expectNoSidewaysScroll(page);
});

test('story_7_3: dots are where their price and stars say', async ({ page }) => {
    await openDemoStats(page);
    const plot = (await card(page).getByRole('listbox').boundingBox())!;
    const places = await card(page)
        .getByRole('option')
        .evaluateAll((marks) =>
            marks.map((mark) => {
                const box = mark.getBoundingClientRect();

                return { x: box.x + box.width / 2, y: box.y + box.height / 2, width: box.width, height: box.height };
            }),
        );
    // The last tick is $80.
    for (const [place, [price, stars]] of [
        [0, 2.5],
        [25, 3.5],
        [27.5, 3],
        [35, 3.5],
        [55, 4.5],
        [80, 4.5],
    ].entries()) {
        expect(Math.abs(places[place].x - (plot.x + (price / 80) * plot.width))).toBeLessThan(2);
        const scrolled = await page.evaluate(() => window.scrollY);
        expect(scrolled).toBe(0);
        expect(Math.abs(places[place].y - (plot.y + (1 - stars / 5) * plot.height))).toBeLessThan(2);
        expect(places[place].width).toBeGreaterThanOrEqual(24);
        expect(places[place].height).toBeGreaterThanOrEqual(24);
    }
});

test('story_7_3: anywhere in the plot picks the nearest dot', async ({ page, hasTouch }) => {
    await openDemoStats(page);
    const chart = card(page);
    const plot = chart.getByRole('listbox');
    const box = (await plot.boundingBox())!;
    const tooltip = chart.getByTestId('tooltip');
    const corners = [
        { position: { x: 4, y: box.height - 4 }, name: 'Ember Teacup' },
        { position: { x: box.width - 4, y: box.height / 2 }, name: 'Cedar Wren' },
        { position: { x: box.width * 0.6, y: 4 }, name: 'Brass Kettledrum and Dusty Compass' },
    ];
    for (const { position, name } of corners) {
        if (hasTouch) await plot.tap({ position });
        else await plot.hover({ position });
        await expect(tooltip).toContainText(name);
    }
    if (hasTouch) return;

    // After a click it stays when the mouse goes away.
    await plot.click({ position: corners[0].position });
    await chart.getByRole('heading').hover();
    await expect(tooltip).toContainText('Ember Teacup');
    await expect(plot).toBeFocused();
});

const others: Whiskey[] = [
    ['Amber Finch', '40.00', '2.0'],
    ['Brass Kettledrum', '60.00', '3.0'],
    ['Cedar Wren', '80.00', '1.0'],
    ['Dusty Compass', '97.00', '5.0'],
];
const longName = `${'Extraordinarily Long Winded Whiskey '.repeat(6)}${'Unbroken'.repeat(8)}`;
const last = (whiskey: Whiskey): [Whiskey[], number] => [[...others, whiskey], 4];

for (const [where, whiskeys, bestBuy] of [
    ['at the far left', [['Zinc Heron', '0.00', '0.5'], ...others], 0],
    ['at the top left, with a long name', [[longName, '0.00', '5.0'], ...others], 0],
    ['at the top right, with a long name', ...last([longName, '100.00', '5.0'])],
    ['at the far right', ...last(['Zinc Heron', '100000.00', '3.0'])],
    ['with one price for all', others.map(([name, , stars]): Whiskey => [name, '45.50', stars]), 3],
    ['with everything free', others.map(([name, , stars]): Whiskey => [name, '0.00', stars]), 3],
] as [string, Whiskey[], number][]) {
    test(`story_7_3: the best buy's label fits ${where}`, async ({ page }) => {
        await page.setViewportSize({ width: 320, height: 640 });
        await openWith(page, whiskeys, bestBuy);
        const chart = card(page);
        const label = chart.getByTestId('best-buy');
        await expect(label).toContainText(whiskeys[bestBuy][0]);
        await expectInside(label, chart);
        for (const dot of await chart.getByTestId('dot').all()) {
            await expectInside(dot, chart);
            const [dotBox, labelBox] = [(await dot.boundingBox())!, (await label.boundingBox())!];
            expect(dotBox.y).toBeGreaterThanOrEqual(labelBox.y + labelBox.height);
        }
        await expect(chart.getByRole('option')).toHaveCount(whiskeys.length);
        await expectTooltipsByKeyboard(page, chart);
        await expectNoSidewaysScroll(page);
    });
}

test('story_7_3: too few whiskeys, with a note about the one without a price', async ({ page }) => {
    await signUpNew(page);
    await openBourbon(page, 'Lantern Moth Barrel Proof');
    await rate(page, 4);
    await page.goto('/analytics');
    await expect(card(page).getByTestId('empty')).toHaveText(
        'Rate and price 5 bourbons to see whether price matches your taste.',
    );
    await expect(card(page).getByTestId('note')).toHaveText('Not counted: 1 rated whiskey without a price.');
});
