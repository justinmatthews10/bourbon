import { expect, test, type Locator, type Page } from '@playwright/test';

import {
    addBottles,
    collectConsoleErrors,
    expectAccessible,
    expectNoSidewaysScroll,
    openBourbon,
    rate,
    signUpNew,
} from './support';

const NAME = 'Velvet Plough Bonded';
const PHONE = { width: 375, height: 667 };

const status = (page: Page) => page.getByTestId('status');
const facts = (page: Page) => page.getByTestId('bourbon');
const bottles = (page: Page) => page.getByRole('region', { name: 'Your bottles' });
const tastings = (page: Page) => page.getByTestId('my-tastings');

async function expectInOrder(...parts: Locator[]) {
    const tops = await Promise.all(parts.map(async (part) => (await part.boundingBox())!.y));
    expect(tops).toEqual(tops.toSorted((a, b) => a - b));
}

/** What's at the middle of it is the control itself, not something that covers it. */
const isUncovered = (control: Locator) =>
    control.evaluate((element) => {
        const box = element.getBoundingClientRect();
        const top = document.elementFromPoint(box.x + box.width / 2, box.y + box.height / 2);

        return element.contains(top);
    });

/** Its top edge too, which a bar at the top covers first. */
const topIsUncovered = (control: Locator) =>
    control.evaluate((element) => {
        const box = element.getBoundingClientRect();

        return element.contains(document.elementFromPoint(box.x + box.width / 2, box.y + 2));
    });

test('story 2.1: on a phone, the page starts with the name and what can be done', async ({ page }) => {
    await page.setViewportSize(PHONE);
    await signUpNew(page);
    await openBourbon(page, NAME);
    const name = page.getByRole('heading', { level: 1 });
    await expect(name).toHaveCount(1);
    for (const part of [name, page.getByRole('link', { name: 'Add bottle' }), page.getByTestId('rate')])
        await expect(part).toBeInViewport({ ratio: 1 });
    await expectInOrder(name, page.getByTestId('shelf-bar'), facts(page), tastings(page));

    await addBottles(page);
    await expectInOrder(name, page.getByTestId('shelf-bar'), bottles(page), tastings(page), facts(page));

    await page.setViewportSize({ width: 1280, height: 800 });
    await expect(name).toHaveCount(1);
    await expectInOrder(name, page.getByTestId('shelf-bar'), facts(page), bottles(page), tastings(page));
});

test('story 2.1: after adding, the page says so by name and shows where to go next', async ({ page }) => {
    const errors = collectConsoleErrors(page);
    await signUpNew(page);
    for (const size of [PHONE, { width: 320, height: 568 }, { width: 1280, height: 800 }]) {
        await page.setViewportSize(size);
        await openBourbon(page, NAME);
        await addBottles(page, 2);

        await expect(status(page)).toHaveText(`Added 2 bottles of ${NAME} to your stash.`);
        await expect(status(page)).toBeFocused();
        const panel = page.getByTestId('added');
        await expect(panel).toBeInViewport({ ratio: 1 });
        await expect(panel.getByRole('link')).toHaveText(['View my stash', 'Add another whiskey', 'Rate a pour']);
        // Only one button is filled in: not the one that adds, which would look as if that still had to be done.
        const color = (link: Locator) => link.evaluate((element) => getComputedStyle(element).backgroundColor);
        const add = page.getByRole('link', { name: 'Add bottle' });
        expect(await color(add)).toBe(await color(panel.getByRole('link', { name: 'Add another whiskey' })));
        expect(await color(add)).not.toBe(await color(panel.getByRole('link', { name: 'View my stash' })));
        await expectNoSidewaysScroll(page);
    }
    for (const colorScheme of ['light', 'dark'] as const) {
        await page.emulateMedia({ colorScheme });
        await expectAccessible(page, errors);
    }

    await page.getByTestId('added').getByRole('link', { name: 'Rate a pour' }).click();
    await expect(page.getByTestId('tasting-form')).toBeVisible();
    await expect(page.getByTestId('added')).toHaveCount(0);

    await addBottles(page);
    await page.getByRole('link', { name: 'Add another whiskey' }).click();
    await expect(page).toHaveURL(/\/catalog\?add=owned$/);

    await openBourbon(page, NAME);
    await addBottles(page);
    await page.getByRole('link', { name: 'View my stash' }).click();
    await expect(page.getByTestId('shelf-row')).toContainText(NAME);
});

test('story 2.7: nothing with keyboard focus is behind the notice or the tab bar', async ({ page }) => {
    // WebKit's Tab key skips links. With Alt it doesn't.
    const tab = test.info().project.name.startsWith('webkit') ? 'Alt+Tab' : 'Tab';
    await signUpNew(page);
    await openBourbon(page, NAME);
    await addBottles(page, 6);
    await page.setViewportSize({ width: 320, height: 568 });
    const last = page.getByTestId('bottle').last();
    await last.getByRole('button', { name: /^Finish this/ }).click();
    await expect(status(page)).toContainText('finished');

    await last.getByRole('link', { name: /^Change or remove/ }).focus();
    for (let step = 0; step < 18; step++) {
        await page.keyboard.press(`Shift+${tab}`);
        const focused = page.locator(':focus');
        await expect(focused).toBeInViewport();
        expect(await topIsUncovered(focused), await focused.innerText()).toBe(true);
    }

    await page.goto('/catalog');
    await page.getByRole('searchbox').focus();
    for (let step = 0; step < 18; step++) {
        await page.keyboard.press(tab);
        expect(await isUncovered(page.locator(':focus'))).toBe(true);
    }
});

test('story 2.7: undo leaves the page where it was', async ({ page }) => {
    await signUpNew(page);
    await openBourbon(page, NAME);
    await addBottles(page, 6);
    await page.setViewportSize(PHONE);
    // The first stays first when it's open, so nothing in the list changes places.
    await page
        .getByTestId('bottle')
        .first()
        .getByRole('button', { name: /^Open this/ })
        .click();
    await expect(status(page)).toHaveText(`${NAME} opened.`);
    await page.evaluate(() => window.scrollTo({ top: 900, behavior: 'instant' }));

    // Not click(): that scrolls by itself first.
    await page.getByTestId('undo').dispatchEvent('click');
    await expect(status(page)).toHaveText(`Undone. ${NAME} is sealed again.`);
    await expect(status(page)).toBeFocused();
    await expect(status(page)).toBeInViewport({ ratio: 1 });
    // Give or take the line with the date.
    expect(await page.evaluate(() => window.scrollY)).toBeGreaterThan(800);
});

test('story 3.1: from an empty Tasted tab to a rating', async ({ page }) => {
    await signUpNew(page);
    await page.goto('/shelf?tab=tasted');
    await page.getByRole('link', { name: 'Rate a pour' }).click();
    await expect(page.getByText('Find the whiskey you tasted, then rate it.')).toBeVisible();
    await page.getByRole('searchbox').fill(NAME);
    await expect(page.getByTestId('result')).toHaveCount(1);
    await page.getByRole('link', { name: `Rate ${NAME}` }).click();
    await expect(page.getByTestId('tasting-form')).toBeVisible();
    await expect(page.getByRole('heading', { name: 'Rate a pour' })).toBeFocused();
    await page.getByTestId('tasting-submit').click();
    await expect(page.getByTestId('stars-error')).not.toBeEmpty();
    await page.getByRole('slider', { name: 'Your rating' }).press('End');
    await expect(page.getByTestId('stars-error')).toBeEmpty();
    await page.getByTestId('tasting-submit').click();
    await expect(page.getByTestId('tasting')).toHaveCount(1);
});

test('story 2.4: after marking one as tasted, rating it is one tap away', async ({ page }) => {
    await signUpNew(page);
    await openBourbon(page, NAME);
    await page.getByRole('button', { name: 'Mark as tasted' }).click();
    await expect(status(page)).toHaveText(`${NAME} is marked as tasted.`);
    await page.getByRole('main').getByRole('link', { name: 'Rate a pour' }).click();
    await expect(page.getByTestId('tasting-form')).toBeVisible();
    await page.getByRole('button', { name: 'Cancel' }).click();
    await rate(page, 4);
});
