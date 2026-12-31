import { expect, test, type Page } from '@playwright/test';

import { collectConsoleErrors, expectAccessible, logIn, logInAsDemo, logOut, newAccount, signUp } from './support';

// Few tests with several steps each: sign-ups are limited to 20 a minute for all browser tests together.

async function openProfile(page: Page) {
    const account = newAccount();
    await signUp(page, account);
    await page.getByTestId('user-name').click();
    await expect(page.getByRole('heading', { name: 'Your profile' })).toBeVisible();

    return account;
}

/** Google is never part of these tests, so this shows what someone who only logs in with Google sees. */
async function showDeletePageAs(page: Page, proof: 'recent_google_login' | 'old_google_login') {
    await page.route('**/profile/delete', async (route) => {
        const response = await route.fetch();
        const body = (await response.text()).replace('"proof":"password"', `"proof":"${proof}"`);
        await route.fulfill({ response, body });
    });
    await page.goto('/profile/delete');
    await expect(page.getByRole('heading', { name: 'Delete account' })).toBeVisible();
    await page.unroute('**/profile/delete');
}

test('story 0.3: rename, get the password wrong, delete, and nothing private is left', async ({ page }) => {
    const account = await openProfile(page);
    const name = page.getByLabel('Name', { exact: true });
    const password = page.getByLabel('Password', { exact: true });

    await test.step('rename', async () => {
        await expect(name).toHaveValue(account.name);
        await expect(page.getByTestId('profile-email')).toHaveText(account.email);
        await expect(page.getByTestId('profile-logins')).toHaveText('Email and password');

        await name.fill('');
        await page.getByTestId('profile-form-submit').click();
        await expect(page.getByTestId('name-error')).toHaveText('Enter your name.');
        await expect(name).toBeFocused();

        await name.fill('Robin Taster');
        await page.getByTestId('profile-form-submit').click();
        await expect(page.getByTestId('status')).toHaveText('Your name is saved.');
        await expect(page.getByTestId('user-name')).toHaveText('Robin Taster');

        await page.reload();
        await expect(name).toHaveValue('Robin Taster');
        await expect(page.getByTestId('status')).toBeHidden();
    });

    await test.step('a wrong password deletes nothing', async () => {
        await page.getByTestId('profile-delete').click();
        await expect(page.getByText("This can't be undone.")).toBeVisible();
        await expect(page.getByTestId('delete-email')).toHaveText(account.email);
        for (const lost of ['your stash and wishlist', 'your ratings and notes', 'your photos'])
            await expect(page.getByRole('listitem').filter({ hasText: lost })).toBeVisible();
        await password.fill('not the password');
        await page.getByTestId('delete-form-submit').click();
        await expect(page.getByTestId('password-error')).toHaveText("That's not your password.");
        await expect(password).toBeFocused();
        await expect(password).toHaveValue('');

        await page.getByRole('link', { name: 'Keep my account' }).click();
        await expect(page.getByTestId('profile-email')).toHaveText(account.email);
    });

    await test.step('delete', async () => {
        await page.getByTestId('profile-delete').click();
        await password.fill(account.password);
        await page.getByTestId('delete-form-submit').click();
        await expect(page).toHaveURL(/\/login$/);
        await expect(page.getByTestId('status')).toHaveText('Your account is deleted.');
    });

    await test.step('Back shows nothing private', async () => {
        for (let step = 0; step < 2; step++) {
            // The login page is already showing, so wait for Back to load it again.
            const sentToLogin = page.waitForResponse((response) => new URL(response.url()).pathname === '/login');
            await page.goBack();
            await sentToLogin;
            await expect(page.getByTestId('status')).toBeHidden();
            await expect(page.getByTestId('login-form')).toBeVisible();
            await expect(page.getByTestId('user-name')).toHaveCount(0);
            await expect(page.getByText(account.email)).toHaveCount(0);
        }
    });

    await test.step("the old login doesn't work", async () => {
        await page.goto('/login');
        await page.getByLabel('Email', { exact: true }).fill(account.email);
        await password.fill(account.password);
        await page.getByTestId('login-submit').click();
        await expect(page.getByTestId('email-error')).toHaveText("That email and password don't match an account.");
    });
});

test('story 0.3: profile pages are accessible, and an old Google login is done again first', async ({ page }) => {
    const errors = collectConsoleErrors(page);
    await openProfile(page);

    for (const colorScheme of ['light', 'dark'] as const) {
        await test.step(colorScheme, async () => {
            await page.emulateMedia({ colorScheme });
            await page.goto('/profile');
            await page.getByTestId('profile-form-submit').click();
            await expect(page.getByTestId('status')).toBeVisible();
            await expectAccessible(page, errors);

            await page.getByTestId('profile-delete').click();
            await page.getByTestId('delete-form-submit').click();
            await expect(page.getByTestId('password-error')).toHaveText('Enter your password.');
            await expectAccessible(page, errors);

            await showDeletePageAs(page, 'recent_google_login');
            await expect(page.getByTestId('delete-form-submit')).toBeVisible();
            await expect(page.getByLabel('Password', { exact: true })).toHaveCount(0);
            await expectAccessible(page, errors);

            await showDeletePageAs(page, 'old_google_login');
            await expect(page.getByTestId('google-login-too-old')).toBeVisible();
            await expect(page.getByTestId('delete-form')).toHaveCount(0);
            await expectAccessible(page, errors);
        });
    }

    await page.getByTestId('google-login-again-submit').click();
    await expect(page).toHaveURL(/\/login$/);
    await expect(page.getByTestId('google-login')).toBeVisible();
});

test('story 0.3 regression: an old tab changes only the account it shows', async ({ page, context }) => {
    await logIn(page, 'demo@example.test');
    await page.goto('/profile');

    const otherTab = await context.newPage();
    await otherTab.goto('/shelf');
    await logOut(otherTab);
    await expect(otherTab.getByTestId('welcome')).toBeVisible();
    await logIn(otherTab, 'admin@example.test');

    await page.getByLabel('Name', { exact: true }).fill('Wrong Person');
    await page.getByTestId('profile-form-submit').click();
    await expect(page.getByTestId('status')).toHaveText(/different account now, so nothing was changed/);
    await expect(page.getByTestId('profile-email')).toHaveText('admin@example.test');
    await expect(page.getByLabel('Name', { exact: true })).toHaveValue('Admin User');
});

test('story 0.3: "Log out" is on the profile, and only there', async ({ page }) => {
    await logInAsDemo(page);
    await expect(page.getByTestId('logout')).toHaveCount(0);
    await page.getByTestId('user-name').click();
    await expect(page.getByTestId('logout')).toBeInViewport();
    await page.getByTestId('logout').click();
    await expect(page.getByTestId('welcome')).toBeVisible();
});
