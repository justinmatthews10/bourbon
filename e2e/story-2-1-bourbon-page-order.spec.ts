import { expect, test, type Locator, type Page } from '@playwright/test';

import { addBottles, openBourbon, rate, signUpNew } from './support';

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

test('story 2.3: after adding, the new bottle is ready to open', async ({ page }) => {
    await page.setViewportSize(PHONE);
    await signUpNew(page);
    await openBourbon(page, NAME);
    await addBottles(page, 2);

    const open = page
        .getByTestId('bottle')
        .first()
        .getByRole('button', { name: /^Open this/ });
    await expect(open).toBeFocused();
    await expect(open).toHaveAccessibleDescription('Added 2 bottles to your stash.');
    await expect(open).toBeInViewport({ ratio: 1 });
    expect(await isUncovered(open)).toBe(true);
    await expect(status(page)).toBeInViewport({ ratio: 1 });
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
    await expect(page.getByText('Find the bourbon you tasted, then rate it.')).toBeVisible();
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
