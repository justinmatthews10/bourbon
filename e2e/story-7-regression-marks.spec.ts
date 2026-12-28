import AxeBuilder from '@axe-core/playwright';
import { expect, test, type Page } from '@playwright/test';

import { openDemoStats, part, parts } from './analytics-support';
import { collectConsoleErrors, signUpNew } from './support';

const names = ['Amber Finch', 'Brass Kettledrum', 'Cedar Wren', 'Dusty Compass', 'Ember Teacup', 'Fallow Kite'];

// Someone with a mouse and a keyboard, in every browser.
test.use({ hasTouch: false, isMobile: false });

/** The stats page with six dots at first, and with five from the second time on, which takes a second to come. */
async function fewerDotsLater(page: Page) {
    let visits = 0;
    await page.route('**/analytics', async (route) => {
        const response = await route.fetch();
        const body = await response.json();
        const shown = visits++ === 0 ? names : names.slice(0, 5);
        body.props.price_and_rating = {
            chart: {
                whiskeys: shown.map((name, id) => ({ id, name, price: `${(id + 1) * 10}.00`, stars: '4.0' })),
                best_buy: 0,
            },
            not_counted: 0,
        };
        if (visits > 1) await new Promise((done) => setTimeout(done, 1500));
        await route.fulfill({ response, json: body });
    });

    return () => visits;
}

test('story 7 regression: choosing a dot while the page refreshes with fewer of them', async ({ page }) => {
    const errors: string[] = [];
    collectConsoleErrors(page);
    page.on('pageerror', (error) => errors.push(error.message));
    await signUpNew(page);
    const visits = await fewerDotsLater(page);
    await page.getByRole('link', { name: 'Stats', exact: true }).click();
    const card = part(page, 'price-and-rating');
    await expect(card.getByRole('option')).toHaveCount(6);

    // A real change, without leaving the app.
    await page.getByRole('link', { name: 'Catalog', exact: true }).click();
    await page.getByTestId('result').first().click();
    await page.getByRole('link', { name: 'Add bottle' }).click();
    await page.getByTestId('add-submit').click();
    await expect(page.getByTestId('status')).toContainText('Added');

    for (let steps = 0; steps < 6 && !page.url().endsWith('/analytics'); steps++) {
        await page.goBack();
        await page.waitForTimeout(150);
    }
    await expect(page).toHaveURL(/\/analytics$/);
    await expect(card.getByRole('option')).toHaveCount(6);
    // The last dot, before the answer is there.
    await card.getByRole('option').last().scrollIntoViewIfNeeded();
    const box = (await card.getByRole('option').last().boundingBox())!;
    await page.mouse.click(box.x + box.width / 2, box.y + box.height / 2);
    await expect(card.getByTestId('tooltip')).toContainText('Fallow Kite');

    await expect.poll(visits).toBe(2);
    await page.waitForTimeout(2500);
    expect(errors).toEqual([]);
    await expect(page.getByRole('heading', { level: 1 })).toHaveText('Your stats');
    await expect(card.getByRole('option')).toHaveCount(5);
});

test('story 7 regression: Home and End work right after Escape', async ({ page }) => {
    await openDemoStats(page);
    const marks = part(page, 'spending').getByRole('option');
    await marks.nth(4).click();
    await page.keyboard.press('Escape');
    await page.keyboard.press('End');
    await expect(marks.last()).toHaveAttribute('aria-selected', 'true');
});

for (const name of parts.slice(1)) {
    test(`story 7 regression: with a mouse, the tooltip of ${name} can be pointed at, and Escape closes it`, async ({
        page,
    }) => {
        await openDemoStats(page);
        const card = part(page, name);
        const mark = card.getByRole('option').last();
        const tooltip = card.getByTestId('tooltip');
        await mark.hover();
        await expect(mark).toHaveAttribute('aria-selected', 'true');

        // In small steps, as a hand does.
        const box = (await tooltip.boundingBox())!;
        await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2, { steps: 20 });
        const said = await tooltip.innerText();
        await page.mouse.move(box.x + box.width / 2 + 3, box.y + 5, { steps: 5 });
        await expect(tooltip).toHaveText(said, { useInnerText: true });

        await page.keyboard.press('Escape');
        await expect(tooltip).toHaveCount(0);
    });
}

test('story 7 regression: no mark shows a text that its name leaves out', async ({ page }) => {
    await openDemoStats(page);
    // Not part of any group of rules, so it has to be asked for.
    const { violations } = await new AxeBuilder({ page }).withRules(['label-content-name-mismatch']).analyze();
    expect(violations).toEqual([]);
});

test('story 7 regression: zoomed in, the chosen mark and its tooltip are on the screen', async ({ page }) => {
    // A 1280 x 1024 window at 400% zoom (WCAG 2.2, 1.4.10).
    await page.setViewportSize({ width: 320, height: 256 });
    await openDemoStats(page);
    const card = part(page, 'flavors');
    const chart = card.getByRole('listbox');
    // Tab is how people get here, and WebKit skips links with it.
    for (let presses = 0; presses < 40; presses++) {
        await page.keyboard.press('Tab');
        if (await chart.evaluate((element) => element === document.activeElement)) break;
    }
    await expect(chart).toBeFocused();
    await page.keyboard.press('Home');
    const mark = card.getByRole('option').first();
    await expect(mark).toHaveAttribute('aria-selected', 'true');
    await expect.soft(mark).toBeInViewport();
    await expect.soft(card.getByTestId('tooltip')).toBeInViewport();
});

test('story 7 regression: a mouse that lies still does not undo what the keyboard chose', async ({ page }) => {
    // Safari reports the mouse again when the page scrolls below it.
    await page.setViewportSize({ width: 1280, height: 800 });
    await openDemoStats(page);
    const flavors = part(page, 'flavors');
    const before = part(page, 'price-and-rating').getByText('Show as table');

    // Find where the second flavor is once Tab has brought the chart into view, and leave the mouse there.
    await before.focus();
    await page.keyboard.press('Tab');
    await expect(flavors.getByRole('listbox')).toBeFocused();
    await page.waitForTimeout(300);
    const box = (await flavors.getByRole('option').nth(1).boundingBox())!;
    await page.evaluate(() => {
        (document.activeElement as HTMLElement).blur();
        window.scrollTo(0, 0);
    });
    await page.waitForTimeout(300);
    await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2);

    await before.evaluate((summary) => summary.focus({ preventScroll: true }));
    await page.keyboard.press('Tab');
    await page.keyboard.press('End');
    await page.waitForTimeout(500);
    await expect(flavors.getByRole('option').last()).toHaveAttribute('aria-selected', 'true');
});
