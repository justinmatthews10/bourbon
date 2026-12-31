import { expect, test } from '@playwright/test';

import { fillSignUp, logInAsDemo, logOut, newAccount } from './support';

test('story 0.1 regression: signing up offline says why and keeps the form', async ({ page, context }) => {
    const account = newAccount();
    await fillSignUp(page, account);
    await context.setOffline(true);
    await page.getByTestId('register-submit').click();

    await expect(page.getByTestId('request-problem')).toHaveText(/Check your connection/);
    await expect(page.getByLabel('Email', { exact: true })).toHaveValue(account.email);
    await expect(page.getByLabel('Password', { exact: true })).toHaveValue(account.password);
});

test('story 0.1 regression: a new login attempt clears the old message', async ({ page, context }) => {
    await page.goto('/login');
    await page.getByLabel('Email', { exact: true }).fill(newAccount().email);
    await page.getByLabel('Password', { exact: true }).fill('not the password');
    await page.getByTestId('login-submit').click();
    await expect(page.getByTestId('email-error')).not.toBeEmpty();

    await context.setOffline(true);
    await page.getByTestId('login-submit').click();
    await expect(page.getByTestId('request-problem')).toHaveText(/Check your connection/);
    await expect(page.getByTestId('email-error')).toBeEmpty();
});

test('story 0.1 regression: logging out offline says why', async ({ page, context }) => {
    await logInAsDemo(page);
    await page.goto('/profile');
    await context.setOffline(true);
    await page.getByTestId('logout').click();

    await expect(page.getByTestId('request-problem')).toHaveText(/Check your connection/);
});

for (const [status, message] of [
    [429, /Too many tries/],
    [500, /went wrong on our side/],
] as const) {
    test(`story 0.1 regression: a ${status} on sign-up keeps what was typed`, async ({ page }) => {
        const account = newAccount();
        // The server's side of this is covered by story_0_1_regression_failed_submit_keeps_the_form.
        await page.route('**/register', (route) =>
            route.request().method() === 'POST' ? route.fulfill({ status, body: '' }) : route.continue(),
        );
        await fillSignUp(page, account);
        await page.getByTestId('register-submit').click();

        await expect(page.getByTestId('request-problem')).toHaveText(message);
        await expect(page.getByLabel('Email', { exact: true })).toHaveValue(account.email);
    });
}

test('story 0.1 regression: Back after logging out does not show the account', async ({ page }) => {
    await logInAsDemo(page);
    await logOut(page);
    await expect(page.getByTestId('welcome')).toBeVisible();

    await page.goBack();
    await expect(page).toHaveURL(/\/login$/);
    await expect(page.getByTestId('user-name')).toHaveCount(0);
});

test('story 0.1 regression: Back is safe when the session had already ended', async ({ page, context }) => {
    await logInAsDemo(page);
    await page.goto('/profile');
    await context.clearCookies({ name: 'bourbon_session' });
    await page.getByTestId('logout').click();
    await expect(page.getByTestId('welcome')).toBeVisible();

    await page.goBack();
    await expect(page).toHaveURL(/\/login$/);
    await expect(page.getByTestId('user-name')).toHaveCount(0);
});

test('story 0.1 regression: Back is safe after logging out in another tab', async ({ page, context }) => {
    await logInAsDemo(page);
    await page.goto('/shelf');
    await expect(page.getByTestId('user-name')).toBeVisible();
    await page.goto('/up');

    const other = await context.newPage();
    await other.goto('/shelf');
    await logOut(other);
    await expect(other.getByTestId('welcome')).toBeVisible();

    await page.goBack();
    await expect(page).toHaveURL(/\/login$/);
    await expect(page.getByTestId('user-name')).toHaveCount(0);
});
