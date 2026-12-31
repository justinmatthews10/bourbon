import { randomUUID } from 'node:crypto';
import { expect, test, type Locator, type Page } from '@playwright/test';

import { collectConsoleErrors, expectAccessible, expectNoSidewaysScroll, openBourbon, signUpNew } from './support';

const WITH_RELEASES = 'Lantern Moth Barrel Proof';
const PLAIN = 'Velvet Plough Bonded';

const status = (page: Page) => page.getByTestId('status');
const shelfState = (page: Page) => page.getByTestId('shelf-state');
const save = (page: Page) => page.getByTestId('add-submit');
const field = (page: Page, label: string) => page.getByLabel(label, { exact: true });

test('story_2_1_add_owned_in_3_taps', async ({ page }) => {
    const errors = collectConsoleErrors(page);
    await signUpNew(page);
    await page.goto('/catalog');
    await page.getByRole('searchbox').fill(WITH_RELEASES);
    await expect(page.getByTestId('result')).toHaveCount(1);

    let taps = 0;
    const tap = async (target: Locator) => {
        // Nothing to scroll for in between: it's three taps, not three and a search for the button.
        await expect(target).toBeInViewport({ ratio: 1 });
        await target.click();
        taps += 1;
    };
    await tap(page.getByRole('link', { name: `Add ${WITH_RELEASES}` }));
    await tap(page.getByRole('radio', { name: 'Owned' }));
    await tap(save(page));

    await expect(status(page)).toHaveText(`Added ${WITH_RELEASES} to your stash.`);
    expect(taps).toBe(3);
    await expect(shelfState(page)).toHaveText('Owned · 1 sealed');
    await expect(page.getByTestId('bottle')).toHaveCount(1);
    await expect(page.getByTestId('bottle')).toContainText('750 ml');

    await page.goto(`/catalog?q=${encodeURIComponent(WITH_RELEASES)}`);
    await expect(page.getByTestId('on-shelf')).toHaveText('Owned · 1 sealed');
    await page.goto('/shelf');
    await expect(page.getByTestId('shelf-row')).toContainText(WITH_RELEASES);
    expect(errors).toEqual([]);
});

test('stories 2.2 and 2.3: a release, a price and three at once', async ({ page }) => {
    await signUpNew(page);
    await openBourbon(page, WITH_RELEASES);
    await page.getByRole('link', { name: 'Add bottle' }).click();
    await expect(page.getByRole('radio', { name: 'Owned' })).toBeChecked();
    await page.getByRole('button', { name: /^Add release, price/ }).click();
    await expect(field(page, 'How many?')).toBeFocused();
    await field(page, 'How many?').fill('30');
    await field(page, 'Release (optional)').selectOption({ label: 'Batch A124 (batch)' });
    await field(page, 'Price you paid, in dollars').fill('89.99');
    await field(page, 'Store').fill('Corner Shop');
    await field(page, 'Day you bought it').fill('2026-03-07');
    await field(page, 'Bottle size').selectOption('1000 ml');
    await save(page).click();

    await expect(page.getByTestId('count-error')).toHaveText('Enter a whole number from 1 to 24.');
    await expect(field(page, 'How many?')).toBeFocused();
    await expect(field(page, 'Store')).toHaveValue('Corner Shop');
    await field(page, 'How many?').fill('');
    await save(page).click();
    await expect(page.getByTestId('count-error')).toHaveText('Enter a whole number from 1 to 24.');
    await field(page, 'How many?').fill('3');
    await save(page).click();

    await expect(status(page)).toHaveText(`Added 3 bottles of ${WITH_RELEASES} to your stash.`);
    await expect(page.getByTestId('bottle')).toHaveCount(3);
    for (const bottle of await page.getByTestId('bottle').all()) {
        await expect(bottle).toContainText('Sealed · Batch A124');
        await expect(bottle).toContainText('1000 ml · $89.99 · Corner Shop');
        await expect(bottle).toContainText('Bought Mar 7, 2026');
    }
});

test('story 2.4: from the wishlist to found it, and to tasted by hand', async ({ page }) => {
    await signUpNew(page);
    await openBourbon(page, PLAIN);
    await expect(shelfState(page)).toHaveText('Not in your stash');
    await page.getByRole('button', { name: 'Mark as tasted' }).click();
    await expect(shelfState(page)).toHaveText('Tasted');
    await page.getByRole('button', { name: 'Add to wishlist' }).click();
    await expect(shelfState(page)).toHaveText('On your wishlist');

    await page.goto('/shelf');
    await expect(page.getByTestId('shelf-empty')).toContainText('Your stash is empty.');
    await page.getByRole('link', { name: 'Wishlist (1)' }).click();
    await page.getByRole('link', { name: `Found it: ${PLAIN}` }).click();
    await save(page).click();
    await expect(status(page)).toHaveText(`Found it. ${PLAIN} moved to your stash.`);
    await expect(page.getByTestId('added')).toBeVisible();
    await expect(shelfState(page)).toHaveText('Owned · 1 sealed');
});

test('story 2.1: the same form sent several times at once adds one bottle', async ({ page }) => {
    await signUpNew(page);
    await openBourbon(page, PLAIN);
    const address = `${new URL(page.url()).pathname}/shelf`;

    const statuses = await page.evaluate(async (address) => {
        const body = JSON.stringify({ state: 'owned', shown: null, shown_newest: 0 });
        const person = sessionStorage.getItem('lastPersonId')!;
        const headers = { 'content-type': 'application/json', 'x-shown-person': person };
        const post = () => fetch(address, { method: 'POST', headers, body });

        return (await Promise.all(Array.from({ length: 6 }, post))).map((response) => response.status);
    }, address);
    expect(statuses).toEqual(Array(6).fill(200));

    await page.reload();
    await expect(shelfState(page)).toHaveText('Owned · 1 sealed');

    // Back to a form that was sent already, and once more.
    await page.getByRole('link', { name: 'Add bottle' }).click();
    await save(page).click();
    await expect(shelfState(page)).toHaveText('Owned · 2 sealed');
    await page.goBack();
    await save(page).click();
    await expect(status(page)).toContainText('Nothing was added this time.');
    await expect(page.getByTestId('added')).toHaveCount(0);
    await expect(shelfState(page)).toHaveText('Owned · 2 sealed');
});

test('story 2.5: a suggestion can go on my shelf right after sending it', async ({ page }) => {
    const name = `Zinc Plover ${randomUUID().slice(0, 8)}`;
    await signUpNew(page);
    await page.goto(`/suggestions/create?name=${encodeURIComponent(name)}`);
    await field(page, 'Brand').fill(name);
    await field(page, 'Distillery').fill('Made-Up Hollow');
    await field(page, 'Proof').fill('95.5');
    await page.getByTestId('suggestion-submit').click();
    await expect(page.getByTestId('review-notice')).toContainText('Pending review');
    await page.getByRole('link', { name: 'Add bottle' }).click();
    await save(page).click();
    await expect(shelfState(page)).toHaveText('Owned · 1 sealed');
    await page.goto('/shelf');
    await expect(page.getByTestId('shelf-row')).toContainText(name);
});

test('story 2.1: when the connection drops, the form says so and keeps what was typed', async ({ page, context }) => {
    await signUpNew(page);
    await openBourbon(page, PLAIN);
    await page.getByRole('link', { name: 'Add bottle' }).click();
    await page.getByRole('button', { name: /^Add price/ }).click();
    await field(page, 'Store').fill('Corner Shop');
    await context.setOffline(true);
    await save(page).click();
    await expect(page.getByTestId('request-problem')).toContainText("Couldn't reach Bourbon Rack.");
    await context.setOffline(false);
    await expect(field(page, 'Store')).toHaveValue('Corner Shop');
    await save(page).click();
    await expect(page.getByTestId('bottle')).toContainText('Corner Shop');
});

test('story 2.1: adding works by keyboard, is accessible in light and dark, and fits the narrowest phone', async ({
    page,
}) => {
    const errors = collectConsoleErrors(page);
    await signUpNew(page);
    await openBourbon(page, WITH_RELEASES);
    const bourbon = page.url();
    await page.goto(`${bourbon}/shelf/create`);
    await save(page).click();
    await expect(page.getByText('Choose Owned, Tasted or Wishlist.')).toBeVisible();
    await expect(page.getByRole('radio', { name: 'Owned' })).toBeFocused();
    await page.keyboard.press('ArrowDown');
    await expect(page.getByRole('radio', { name: 'Tasted' })).toBeChecked();
    await page.keyboard.press('ArrowUp');
    await expect(page.getByRole('radio', { name: 'Owned' })).toBeChecked();

    await page.setViewportSize({ width: 320, height: 640 });
    for (const colorScheme of ['light', 'dark'] as const) {
        await page.emulateMedia({ colorScheme });
        for (const path of [
            `${bourbon}/shelf/create?state=owned`,
            bourbon,
            '/shelf',
            '/shelf?tab=wishlist',
            '/catalog',
        ]) {
            await page.goto(path);
            await expectNoSidewaysScroll(page);
            await expectAccessible(page, errors);
        }
        await page.goto(`${bourbon}/shelf/create?state=owned`);
        await page.getByRole('button', { name: /^Add release, price/ }).click();
        await expectNoSidewaysScroll(page);
        await expectAccessible(page, errors);
    }
});
