import { expect, test, type Page } from '@playwright/test';

import { logInAsDemo } from './support';

const appName = (page: Page) => page.getByRole('link', { name: 'Bourbon Rack', exact: true });

/** Two private pages in the history, both opened by clicking. */
async function openStashThenCatalog(page: Page) {
    await logInAsDemo(page);
    await page.getByRole('link', { name: 'Catalog', exact: true }).click();
    await expect(page.getByRole('heading', { name: 'Catalog' })).toBeVisible();
}

async function logOutInAnotherTab(page: Page) {
    const other = await page.context().newPage();
    await other.goto('/shelf');
    await other.getByTestId('logout').click();
    await expect(other.getByTestId('welcome')).toBeVisible();
    await other.close();
}

/** Goes Back and fails if the account shows even for a moment before the login page does. */
async function expectBackIsSafe(page: Page) {
    await page.evaluate(() => {
        const seen = () => document.querySelector('[data-testid="user-name"]') && (document.title = 'account shown');
        new MutationObserver(seen).observe(document.body, { childList: true, subtree: true });
    });
    const askedServer = page.waitForResponse((response) => new URL(response.url()).pathname === '/login', {
        timeout: 5_000,
    });
    await page.goBack();
    await expect(page.getByTestId('user-name')).toHaveCount(0);
    await askedServer;
    await expect(page.getByTestId('login-form')).toBeVisible();
    await expect(page.getByTestId('user-name')).toHaveCount(0);
    await expect(page).not.toHaveTitle('account shown');
}

test('sec: Back is safe after the session ended in another tab', async ({ page }) => {
    await openStashThenCatalog(page);
    await logOutInAnotherTab(page);
    await appName(page).click();
    await expect(page).toHaveURL(/\/login$/);

    await expectBackIsSafe(page);
    await expectBackIsSafe(page);
});

test('sec: Back is safe after the server dropped the session', async ({ page, browser, baseURL }) => {
    await openStashThenCatalog(page);
    // Another browser with the same session ends it, so this one still holds a cookie for a session that's gone.
    const elsewhere = await browser.newContext({ baseURL, storageState: await page.context().storageState() });
    await logOutInAnotherTab(await elsewhere.newPage());
    await elsewhere.close();
    await appName(page).click();
    await expect(page).toHaveURL(/\/login$/);

    await expectBackIsSafe(page);
    await expectBackIsSafe(page);
});

test('sec: Back is safe after logging out', async ({ page }) => {
    await openStashThenCatalog(page);
    await page.getByTestId('logout').click();
    await expect(page.getByTestId('welcome')).toBeVisible();

    await expectBackIsSafe(page);
    await expectBackIsSafe(page);
});

/**
 * Browsers can keep a whole page in memory and show it again on Back. The test browsers never do that, so this
 * stands in for it: the login page opens in a frame, which shares the tab's storage, and then the stash is told
 * that it was just brought back.
 */
test('sec: a stash page restored whole by the browser goes to the login page', async ({ page }) => {
    await logInAsDemo(page);
    await logOutInAnotherTab(page);
    await page.evaluate(() => {
        const frame = document.createElement('iframe');
        frame.src = '/login';
        document.body.append(frame);
    });
    await expect(page.frameLocator('iframe').getByTestId('login-form')).toBeVisible();
    await expect(page.getByTestId('user-name')).toBeVisible();

    await page.evaluate(() => window.dispatchEvent(new PageTransitionEvent('pageshow', { persisted: true })));
    await expect(page).toHaveURL(/\/login$/);
    await expect(page.getByTestId('user-name')).toHaveCount(0);
});

test('story 0.1: Back while logged in keeps the search and the place on the page', async ({ page }) => {
    await openStashThenCatalog(page);
    await page.getByRole('searchbox').fill('a');
    await expect(page.getByTestId('result-count')).toContainText('"a"');
    const last = page.getByTestId('result').last();
    await last.scrollIntoViewIfNeeded();
    const place = await page.evaluate(() => window.scrollY);
    expect(place).toBeGreaterThan(0);
    // Inertia notes the place a moment after scrolling stops.
    await expect.poll(() => page.evaluate(() => history.state.documentScrollPosition?.top)).toBe(place);
    await last.click();
    await expect(page.getByTestId('bourbon')).toBeVisible();

    const asked: string[] = [];
    page.on('request', (request) => asked.push(request.url()));
    await page.goBack();
    await expect(page.getByRole('searchbox')).toHaveValue('a');
    await expect(page.getByTestId('user-name')).toBeVisible();
    await expect.poll(() => page.evaluate(() => window.scrollY)).toBe(place);
    // Straight from the browser's own history, without asking the server.
    expect(asked.filter((url) => url.includes('/catalog'))).toEqual([]);
});
