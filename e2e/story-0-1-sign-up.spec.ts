import { expect, test } from '@playwright/test';

import { birthDate, collectConsoleErrors, expectAccessible, newAccount, signUp } from './support';

test('story 0.1: sign up, log out, log in', async ({ page }) => {
    const account = newAccount();

    await signUp(page, account);
    await expect(page).toHaveURL(/\/shelf$/);
    await expect(page.getByTestId('shelf-empty')).toBeVisible();
    await expect(page.getByTestId('user-name')).toHaveText(account.name);

    await page.getByTestId('logout').click();
    await expect(page.getByTestId('welcome')).toBeVisible();

    await page.goto('/shelf');
    await expect(page).toHaveURL(/\/login$/);

    await page.getByLabel('Email', { exact: true }).fill(account.email);
    await page.getByLabel('Password', { exact: true }).fill(account.password);
    await page.getByTestId('login-submit').click();
    await expect(page).toHaveURL(/\/shelf$/);
    await expect(page.getByTestId('shelf-empty')).toBeVisible();
});

test('story 0.1: under 21 is rejected next to the date of birth', async ({ page }) => {
    const account = newAccount();

    await signUp(page, account, birthDate(18));

    const dateOfBirth = page.getByLabel('Date of birth');
    const error = page.getByTestId('date_of_birth-error');
    await expect(error).not.toBeEmpty();
    await expect(dateOfBirth).toHaveAttribute('aria-invalid', 'true');
    await expect(dateOfBirth).toHaveAttribute('aria-describedby', /date_of_birth-error/);
    await expect(dateOfBirth).toBeFocused();
    await expect(page).toHaveURL(/\/register$/);
    await expect(page.getByLabel('Email', { exact: true })).toHaveValue(account.email);
    await expect(page.getByLabel('Password', { exact: true })).toHaveValue('');
});

for (const path of ['/register', '/login']) {
    test(`story 0.1: ${path} has no console errors or a11y violations`, async ({ page }) => {
        const errors = collectConsoleErrors(page);

        await page.goto(path);
        await expect(page.getByRole('heading', { level: 1 })).toBeVisible();
        await expectAccessible(page, errors);
    });
}

test('story 0.1: /shelf has no console errors or a11y violations', async ({ page }) => {
    const errors = collectConsoleErrors(page);

    await signUp(page, newAccount());
    await expect(page.getByTestId('shelf-empty')).toBeVisible();
    await expectAccessible(page, errors);
});
