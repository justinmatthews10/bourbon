import { readFile } from 'node:fs/promises';

import { expect, test } from '@playwright/test';

import {
    addBottles,
    collectConsoleErrors,
    expectAccessible,
    expectNoSidewaysScroll,
    newAccount,
    openBourbon,
    rate,
    signUpNew,
} from './support';

test('story 6.1: download your data, and log out all phones', async ({ page, request, browserName }) => {
    const account = newAccount();
    const errors = collectConsoleErrors(page);
    await signUpNew(page, account);
    await openBourbon(page, 'Crooked Ladder Top Rung');
    await addBottles(page);
    await rate(page, 4.5);

    // A phone app logs in by itself, without the browser's cookies.
    const login = await request.post('/api/login', { data: { email: account.email, password: account.password } });
    const { token } = await login.json();
    const headers = { Authorization: `Bearer ${token}` };
    const fromPhone = await (await request.get('/api/me/export', { headers })).json();
    expect(fromPhone.bourbons[0]).toMatchObject({ shelf: 'owned', ratings: [{ stars: 4.5 }] });

    await page.goto('/profile');
    const names = {
        'bourbon.json': '"stars": 4.5',
        'stash.csv': ',1,4.5',
        'bottles.csv': ',sealed,',
        'ratings.csv': ',4.5,',
    };
    for (const [name, text] of Object.entries(names)) {
        const waiting = page.waitForEvent('download');
        await page.getByTestId(`download-${name}`).click();
        const download = await waiting;
        expect(download.suggestedFilename()).toBe(name);
        expect(await readFile(await download.path(), 'utf8')).toContain(text);
    }
    await expect(page).toHaveURL(/\/profile$/);

    for (const colorScheme of ['light', 'dark'] as const) {
        await page.emulateMedia({ colorScheme });
        await expectAccessible(page, errors);
    }
    await page.screenshot({ path: `.graph/profile-${browserName}.png`, fullPage: true });
    const size = page.viewportSize();
    await page.setViewportSize({ width: 320, height: 640 });
    await expectNoSidewaysScroll(page);
    if (size) await page.setViewportSize(size);

    await expect(page.getByTestId('phone-logins')).toContainText('1 phone');
    await page.getByTestId('phone-logins-form-submit').click();
    await expect(page.getByTestId('status')).toHaveText('No phone is logged in any more.');
    await expect(page.getByTestId('phone-logins')).toHaveCount(0);
    expect((await request.get('/api/me/export', { headers })).status()).toBe(401);
});

test('story 6.1: phone logins at the same moment all work', async ({ page, request }) => {
    const { email, password } = newAccount();
    await signUpNew(page, { name: 'Sam Taster', email, password });
    // An address of its own, because so many logins would use up the limit of the other tests.
    const part = () => Math.floor(Math.random() * 250) + 1;
    const from = { 'x-forwarded-for': `10.9.${part()}.${part()}` };
    for (let round = 0; round < 4; round++) {
        const logins = await Promise.all(
            [1, 2, 3, 4].map(() => request.post('/api/login', { headers: from, data: { email, password } })),
        );
        for (const login of logins) {
            expect(login.status()).toBe(200);
            const { token } = await login.json();
            const headers = { Authorization: `Bearer ${token}` };
            expect((await request.get('/api/me/export', { headers })).status()).toBe(200);
        }
    }
});

test('story 6.1: a download after the login ended leads through the login page to the profile', async ({ page }) => {
    const account = newAccount();
    await signUpNew(page, account);
    await page.goto('/profile');
    await page.context().clearCookies();

    await page.getByTestId('download-stash.csv').click();
    await page.getByLabel('Email', { exact: true }).fill(account.email);
    await page.getByLabel('Password', { exact: true }).fill(account.password);
    await page.getByTestId('login-submit').click();
    await expect(page).toHaveURL(/\/profile$/);
    await expect(page.getByTestId('download-stash.csv')).toBeVisible();
});
