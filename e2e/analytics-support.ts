import { expect, type Locator, type Page } from '@playwright/test';

import { logIn } from './support';

/**
 * Someone whose shelf fills every chart (database/seeders/analytics_shelf.rs). Look, but change nothing of theirs. Their
 * dates move along with the real today, so don't expect a certain month or number of days since.
 */
export async function openDemoStats(page: Page) {
    await logIn(page, 'stats@example.test');
    await page.goto('/analytics');
    await expect(page.getByRole('heading', { level: 1, name: 'Your stats' })).toBeVisible();
}

/** The names of the parts of the page, in order. Each is a `data-testid`. */
export const parts = [
    'summary',
    'buy-again',
    'not-tried',
    'distilleries',
    'style-mix',
    'best-styles',
    'rarity-mix',
    'price-and-rating',
    'flavors',
    'proof',
] as const;

/** Those with marks. The others are in words. */
export const charts = parts.slice(3);

export const part = (page: Page, name: (typeof parts)[number]) => page.getByTestId(name);

/** Opens "Show as table" and reads it, without its head. */
export async function tableRows(card: Locator) {
    await card.getByText('Show as table').click();
    await expect(card.getByRole('table')).toBeVisible();

    return card
        .locator('tbody tr')
        .evaluateAll((rows) => rows.map((row) => [...row.children].map((cell) => (cell as HTMLElement).innerText)));
}

/** What a screen reader says for each mark: "Wheated: 4 bottles". */
export const markNames = (card: Locator) =>
    card.getByRole('option').evaluateAll((marks) => marks.map((mark) => mark.getAttribute('aria-label')));

/** The tooltip says what the mark's own name says, only in two lines. */
async function expectTooltipOf(card: Locator, mark: Locator) {
    await expect(mark).toHaveAttribute('aria-selected', 'true');
    const lines = await card.getByTestId('tooltip').locator('p').allInnerTexts();
    expect(await mark.getAttribute('aria-label')).toBe(`${lines[1]}: ${lines[0]}`);
}

/** Goes through every mark with the arrow keys, and closes the tooltip with Escape. */
export async function expectTooltipsByKeyboard(page: Page, card: Locator) {
    const marks = card.getByRole('option');
    // From the part before it, because only the Tab key counts as arriving by keyboard.
    await card.getByRole('listbox').evaluate((chart) => {
        const before = document.createElement('button');
        before.id = 'before-chart';
        chart.before(before);
        before.focus();
    });
    await page.keyboard.press('Tab');
    await page.locator('#before-chart').evaluate((before) => before.remove());
    await expect(card.getByRole('listbox')).toBeFocused();
    await page.keyboard.press('Home');
    for (const mark of await marks.all()) {
        await expectTooltipOf(card, mark);
        await page.keyboard.press('ArrowRight');
    }
    await page.keyboard.press('ArrowLeft');
    await expectTooltipOf(card, marks.nth(Math.max((await marks.count()) - 2, 0)));
    await page.keyboard.press('Escape');
    await expect(card.getByTestId('tooltip')).toHaveCount(0);
}

/** Taps the first and the last mark, and then beside the chart. The page needs `hasTouch`. */
export async function expectTooltipsByTouch(card: Locator) {
    const marks = card.getByRole('option');
    for (const mark of [marks.first(), marks.last()]) {
        await mark.tap();
        await expectTooltipOf(card, mark);
        await expectInsideScreen(card.getByTestId('tooltip'));
    }
    await card.getByRole('heading').tap();
    await expect(card.getByTestId('tooltip')).toHaveCount(0);
}

async function expectInsideScreen(element: Locator) {
    const box = (await element.boundingBox())!;
    expect(box.x).toBeGreaterThanOrEqual(0);
    expect(box.x + box.width).toBeLessThanOrEqual(element.page().viewportSize()!.width);
}
