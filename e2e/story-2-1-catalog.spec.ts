import { expect, test, type Page } from '@playwright/test';

import { collectConsoleErrors, expectAccessible, expectNoSidewaysScroll, logInAsDemo } from './support';

const COMPLETE = 'Lantern Moth Barrel Proof';

const results = (page: Page) => page.getByTestId('result');
const search = (page: Page) => page.getByRole('searchbox');

async function openCatalog(page: Page) {
    await logInAsDemo(page);
    await page.getByRole('link', { name: 'Catalog' }).click();
    await expect(page.getByRole('heading', { name: 'Catalog' })).toBeVisible();
}

async function openBourbon(page: Page, name: string) {
    await search(page).fill(name);
    await expect(page.getByTestId('result-count')).toContainText('"');
    await results(page).filter({ hasText: name }).first().click();
    await expect(page.getByRole('heading', { level: 1, name })).toBeVisible();
}

/** The sample data has no photos or suggestions, so this shows the page as if this bourbon had them. */
async function showBourbonWith(page: Page, changes: [string, string][]) {
    const url = page.url();
    await page.route(url, async (route) => {
        const response = await route.fetch();
        let body = await response.text();
        for (const [from, to] of changes) {
            expect(body).toContain(from);
            body = body.replace(from, to);
        }
        await route.fulfill({ response, body });
    });
    await page.goto(url);
    await page.unroute(url);
}

test('story 2.1: search as you type, open a bourbon, and come back to the same search', async ({ page }) => {
    const errors = collectConsoleErrors(page);
    await openCatalog(page);
    await expect(results(page)).toHaveCount(20);

    await search(page).pressSequentially('proof MOTH');
    await expect(results(page)).toHaveCount(1);
    await expect(page.getByTestId('result-count')).toHaveText('1 whiskey matches "proof MOTH"');
    await expect(search(page)).toBeFocused();
    const result = results(page).first();
    await expect(result).toContainText(COMPLETE);
    await expect(result).toContainText('118.6 proof · 10 years');
    await expect(result.getByTestId('rarity')).toHaveText('Epic ◆◆◆◆');
    await expect(result.getByTestId('bottle-illustration')).toBeVisible();
    await expect(page).toHaveURL(/\/catalog\?q=proof\+MOTH$/);

    await result.click();
    const bourbon = page.getByTestId('bourbon');
    await expect(page.getByRole('heading', { level: 1 })).toHaveText(COMPLETE);
    for (const fact of [
        'Straight bourbon, Wheated, Cask strength',
        '70% corn, 20% wheat, 10% barley',
        'sourced (Made-Up Hollow)',
        'Lantern Moth Cask Strength, Moth BP',
        '$$$$',
    ]) {
        await expect(bourbon).toContainText(fact);
    }
    const releases = page.getByTestId('releases').getByRole('listitem');
    await expect(releases).toHaveCount(4);
    await expect(releases.first()).toContainText('2019');
    await expect(releases.first()).toContainText('Year · 121 proof · Legendary ◆◆◆◆◆');
    await expect(releases.nth(2)).toContainText('Batch · 118.6 proof');

    await page.goBack();
    await expect(search(page)).toHaveValue('proof MOTH');
    await expect(results(page)).toHaveCount(1);
    await page.reload();
    await expect(search(page)).toHaveValue('proof MOTH');
    await expect(results(page)).toHaveCount(1);

    // The search was one step in the history, not one for every letter.
    await page.goBack();
    await expect(page).toHaveURL(/\/shelf$/);
    expect(errors).toEqual([]);
});

test('story 2.1: opening a result right after typing is not undone by the search', async ({ page }) => {
    await openCatalog(page);
    const first = results(page).first();
    const name = await first.locator('.font-medium').innerText();

    await search(page).fill('nothing like this');
    await first.click();

    await expect(page.getByRole('heading', { level: 1, name })).toBeVisible();
    // Longer than the pause after typing.
    await page.waitForTimeout(600);
    await expect(page.getByRole('heading', { level: 1, name })).toBeVisible();
});

test('story 2.1: more pages, no match, and a missing bourbon', async ({ page }) => {
    await openCatalog(page);
    const pages = page.getByRole('navigation', { name: 'Pages of results' });
    // Two or three: the review tests approve bourbons while this runs. Theirs start with Z, after the last sample.
    await expect(pages).toContainText(/Page 1 of [23]/);
    const firstName = await results(page).first().innerText();
    await pages.getByRole('link', { name: 'Next' }).click();
    await expect(pages).toContainText(/Page 2 of [23]/);
    await expect(results(page).filter({ hasText: 'Tin Rooster Full Crow' })).toHaveCount(1);
    await page.goBack();
    await expect(pages).toContainText(/Page 1 of [23]/);
    expect(await results(page).first().innerText()).toBe(firstName);

    await search(page).fill('zzz');
    await expect(page.getByTestId('result-count')).toHaveText('Nothing in the catalog matches "zzz".');
    await page.getByRole('link', { name: 'Show all whiskeys' }).click();
    await expect(search(page)).toHaveValue('');
    await expect(results(page)).toHaveCount(20);

    const missing = await page.goto('/catalog/999999');
    expect(missing?.status()).toBe(404);
});

test('story 2.1: a photo shows its credit, and our drawing takes over when it does not load', async ({ page }) => {
    await openCatalog(page);
    await openBourbon(page, COMPLETE);
    await expect(page.getByTestId('bottle-illustration').filter({ visible: true }).first()).toBeVisible();
    const credit = {
        credit: 'Robin Lens',
        source_url: 'https://photos.example/moth',
        license: 'CC BY 4.0',
        license_url: 'https://creativecommons.org/licenses/by/4.0/',
    };
    const withPhoto: [string, string][] = [
        ['"photo_url":null', '"photo_url":"/storage/products/moth.svg"'],
        ['"photo_credit":null', `"photo_credit":${JSON.stringify(credit)}`],
    ];
    const image = '<svg xmlns="http://www.w3.org/2000/svg" width="30" height="50"><rect width="30" height="50"/></svg>';

    await page.route('**/storage/products/moth.svg', (route) =>
        route.fulfill({ contentType: 'image/svg+xml', body: image }),
    );
    await showBourbonWith(page, withPhoto);
    await expect(page.getByRole('img', { name: `Bottle of ${COMPLETE}` })).toBeVisible();
    const links = page.getByTestId('photo-credit').getByRole('link');
    await expect(links.first()).toHaveAttribute('href', credit.source_url);
    await expect(links.first()).toHaveAttribute('rel', 'noreferrer noopener');
    await expect(links.last()).toHaveAttribute('href', credit.license_url);

    await page.unroute('**/storage/products/moth.svg');
    await page.route('**/storage/products/moth.svg', (route) => route.fulfill({ status: 404 }));
    await showBourbonWith(page, withPhoto);
    await expect(page.getByTestId('bottle-illustration').filter({ visible: true }).first()).toBeVisible();
    await expect(page.getByTestId('bottle-photo').filter({ visible: true })).toHaveCount(0);
});

test('story 2.1: your own suggestion says where it stands', async ({ page }) => {
    const errors = collectConsoleErrors(page);
    await openCatalog(page);
    await openBourbon(page, COMPLETE);
    await expect(page.getByTestId('review-notice')).toHaveCount(0);

    await showBourbonWith(page, [
        ['"review":null', '"review":"pending"'],
        ['"availability":"allocated"', '"availability":null'],
    ]);
    await expect(page.getByTestId('review-notice')).toContainText('Pending review');
    await expect(page.getByTestId('review-notice')).not.toContainText('Reason');

    await showBourbonWith(page, [
        ['"review":null', '"review":"rejected"'],
        ['"rejection_reason":null', '"rejection_reason":"That one is a rye."'],
    ]);
    await expect(page.getByTestId('review-notice')).toContainText('Not added to the catalog');
    await expect(page.getByTestId('review-notice')).toContainText('Reason: That one is a rye.');
    await expectAccessible(page, errors);
});

test('story 2.1: the catalog is accessible in light and dark, and fits the narrowest phone', async ({ page }) => {
    const errors = collectConsoleErrors(page);
    await openCatalog(page);
    for (const colorScheme of ['light', 'dark'] as const) {
        await page.emulateMedia({ colorScheme });
        await page.goto('/catalog');
        await expectAccessible(page, errors);
        await openBourbon(page, COMPLETE);
        await expectAccessible(page, errors);
        await page.goto('/catalog?q=zzz');
        await expectAccessible(page, errors);
    }

    await page.setViewportSize({ width: 320, height: 640 });
    await page.goto('/catalog?q=celebration');
    await expect(results(page)).toHaveCount(1);
    await expectNoSidewaysScroll(page);
    await results(page).click();
    await expect(page.getByTestId('bourbon')).toBeVisible();
    await expectNoSidewaysScroll(page);
});

test('story 2.1: the tab bar stays at the bottom of the screen on every page', async ({ page }) => {
    await logInAsDemo(page);
    await page.setViewportSize({ width: 375, height: 400 });
    await page.goto('/catalog');
    await openBourbon(page, COMPLETE);
    const bourbon = new URL(page.url()).pathname;

    for (const path of [
        '/shelf',
        '/catalog',
        bourbon,
        `${bourbon}/shelf/create`,
        '/friends',
        '/analytics',
        '/recommendations',
        '/profile',
        '/profile/delete',
        '/suggestions/create',
    ]) {
        await page.goto(path);
        for (const top of [0, 150, 100_000]) {
            await page.evaluate((top) => window.scrollTo({ top, behavior: 'instant' }), top);
            const bar = (await page.getByTestId('tab-bar').boundingBox())!;
            expect(Math.round(bar.y + bar.height), `${path} at ${top}`).toBe(400);
        }
    }
});

test('story 2.1: the tab bar makes way for the on-screen keyboard, and comes back', async ({ page }) => {
    // Test browsers have no on-screen keyboard, so this does what one does: it leaves less of the page visible.
    await page.addInitScript(() => {
        const viewport = window.visualViewport!;
        let keyboard = 0;
        Object.defineProperty(viewport, 'height', { get: () => window.innerHeight - keyboard });
        window.addEventListener('test-keyboard', (event) => {
            keyboard = (event as CustomEvent<number>).detail;
            viewport.dispatchEvent(new Event('resize'));
        });
    });
    const keyboard = (height: number) =>
        page.evaluate((detail) => window.dispatchEvent(new CustomEvent('test-keyboard', { detail })), height);
    await logInAsDemo(page);
    await page.setViewportSize({ width: 375, height: 667 });
    await page.goto('/suggestions/create');
    const tabs = page.getByTestId('tab-bar');

    await page.getByLabel('Brand').focus();
    await expect(tabs).toBeVisible();
    await keyboard(300);
    await expect(tabs).toBeHidden();
    // Android can put the keyboard away while the field keeps focus.
    await keyboard(0);
    await expect(tabs).toBeVisible();
    // Safari's own toolbar takes some room too.
    await keyboard(90);
    await expect(tabs).toBeVisible();
});

test('story 2.1: the tab bar is for small screens and never covers a page', async ({ page }) => {
    await logInAsDemo(page);
    const tabs = page.getByTestId('tab-bar');

    for (const width of [320, 1023]) {
        await page.setViewportSize({ width, height: 500 });
        for (const path of ['/catalog', '/profile']) {
            await page.goto(path);
            await expect(page.getByRole('navigation', { name: 'Main' })).toHaveCount(1);
            await page.evaluate(() => window.scrollTo(0, document.documentElement.scrollHeight));
            const bar = await tabs.boundingBox();
            const last = await page.locator('main a, main button').last().boundingBox();
            expect(bar!.height).toBeGreaterThanOrEqual(44);
            expect(last!.y + last!.height).toBeLessThanOrEqual(bar!.y);
        }
        await expectNoSidewaysScroll(page);
    }
    await page.goto('/catalog');
    await expect(tabs.getByRole('link', { name: 'Catalog' })).toHaveAttribute('aria-current', 'page');
    await expect(tabs.getByRole('link', { name: 'Stash' })).not.toHaveAttribute('aria-current');

    await page.setViewportSize({ width: 1024, height: 700 });
    await expect(tabs).toBeHidden();
    await page.getByRole('banner').getByRole('link', { name: 'Stash' }).click();
    await expect(page).toHaveURL(/\/shelf$/);
});
