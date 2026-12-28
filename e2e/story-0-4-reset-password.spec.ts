import { readdir, readFile } from 'node:fs/promises';
import path from 'node:path';
import { expect, test } from '@playwright/test';

import { collectConsoleErrors, expectAccessible, newAccount, signUp } from './support';

const logs = path.join(import.meta.dirname, '../storage/logs');

/** The test server writes its emails to the log instead of sending them. */
async function emailedLink(email: string) {
    const link = new RegExp(String.raw`/reset-password/[\w-]+\?email=${encodeURIComponent(email)}`);
    let found = '';
    await expect(async () => {
        for (const file of await readdir(logs)) {
            if (file.endsWith('.log')) found ||= link.exec(await readFile(path.join(logs, file), 'utf8'))?.[0] ?? '';
        }
        expect(found).not.toBe('');
    }).toPass({ timeout: 10_000 });

    return found;
}

test('story 0.4: forget a password, choose a new one and log in with it', async ({ page }) => {
    const account = newAccount();
    const newPassword = newAccount().password;
    await signUp(page, account);
    await page.getByTestId('logout').click();
    await expect(page.getByTestId('welcome')).toBeVisible();

    await page.goto('/login');
    await page.getByRole('link', { name: 'Forgot your password?' }).click();
    await expect(page.getByRole('heading', { level: 1 })).toHaveText('Reset your password');
    const errors = collectConsoleErrors(page);
    await page.getByLabel('Email', { exact: true }).fill(account.email);
    await page.getByTestId('forgot-password-submit').click();
    await expect(page.getByTestId('status')).toHaveText(/If that email has an account/);
    await expectAccessible(page, errors);

    const outside: string[] = [];
    page.on('request', (request) => {
        const { protocol, origin } = new URL(request.url());
        if (protocol.startsWith('http') && origin !== new URL(page.url()).origin) outside.push(request.url());
    });
    const link = await emailedLink(account.email);
    await page.goto(link);
    await expect(page.getByLabel('Email', { exact: true })).toHaveValue(account.email);
    await expectAccessible(page, errors);
    expect(outside).toEqual([]);

    await page.getByLabel('New password', { exact: true }).fill('too short');
    await page.getByTestId('reset-password-submit').click();
    await expect(page.getByTestId('password-error')).toHaveText(/at least 12 characters/);
    await expect(page.getByLabel('New password', { exact: true })).toBeFocused();

    await page.getByLabel('New password', { exact: true }).fill(newPassword);
    await page.getByTestId('reset-password-submit').click();
    await expect(page).toHaveURL(/\/login$/);
    await expect(page.getByTestId('status')).toHaveText('Your password is changed. Log in with the new one.');

    // A failed login stays here instead of going "back" to the used link.
    await page.getByLabel('Email', { exact: true }).fill(account.email);
    await page.getByLabel('Password', { exact: true }).fill(account.password);
    await page.getByTestId('login-submit').click();
    await expect(page.getByTestId('email-error')).toHaveText(/don't match an account/);
    await expect(page).toHaveURL(/\/login$/);

    await page.getByLabel('Password', { exact: true }).fill(newPassword);
    await page.getByTestId('login-submit').click();
    await expect(page).toHaveURL(/\/shelf$/);
});

test('story 0.4: a link that does not work says so and leads to a new one', async ({ page }) => {
    const errors = collectConsoleErrors(page);
    await page.goto('/reset-password/made-up?email=nobody%40example.com');
    await expect(page.getByRole('heading', { level: 1 })).toHaveText("This link doesn't work");
    await expect(page.getByTestId('dead-link')).toContainText('No password was changed.');
    await expect(page.getByTestId('dead-link')).toBeFocused();
    await expectAccessible(page, errors);

    await page.getByRole('link', { name: 'Get a new link' }).click();
    await expect(page.getByRole('heading', { level: 1 })).toHaveText('Reset your password');
    await page.getByLabel('Email', { exact: true }).fill('nobody');
    await page.getByTestId('forgot-password-submit').click();
    await expect(page.getByTestId('email-error')).toHaveText(/full email address/);
    await expect(page).toHaveURL(/\/forgot-password$/);
});

test('story 0.4: leaving a dead link through the app name forgets it', async ({ page }) => {
    await page.goto('/reset-password/made-up?email=nobody%40example.com');
    await page.getByRole('link', { name: 'Bourbon Rack', exact: true }).click();
    await page.getByRole('link', { name: 'Log in' }).click();
    await expect(page.getByRole('heading', { level: 1 })).toHaveText('Log in');
    await page.getByLabel('Email', { exact: true }).fill(newAccount().email);
    await page.getByLabel('Password', { exact: true }).fill('not the password');
    await page.getByTestId('login-submit').click();

    await expect(page.getByTestId('email-error')).toHaveText(/don't match an account/);
    await expect(page).toHaveURL(/\/login$/);
});
