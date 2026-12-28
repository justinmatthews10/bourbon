import { expect, test, type Page } from '@playwright/test';

import { birthDate, collectConsoleErrors, expectAccessible } from './support';

/** Google itself is never part of these tests, so this shows the page someone sees on their way back. */
async function openDateOfBirthStep(page: Page) {
    await page.route('**/register/google', async (route) => {
        if (route.request().method() !== 'GET') return route.fallback();

        const response = await route.fetch({ url: new URL('/register', route.request().url()).href });
        const body = (await response.text())
            .replace('"component":"auth\\/Register"', '"component":"auth\\/GoogleRegister"')
            .replace('"props":{', '"props":{"account":{"name":"Sam Porter","email":"sam@example.test"},');
        await route.fulfill({ response, body });
    });
    await page.goto('/register/google');
    await expect(page.getByRole('heading', { name: 'One last step' })).toBeVisible();
}

for (const path of ['/login', '/register']) {
    test(`story 0.2: ${path} offers Google login`, async ({ page }) => {
        const errors = collectConsoleErrors(page);
        let askedGoogle = '';
        // Stopped at our own redirect: a browser test can't intercept the page a redirect leads to.
        await page.route('**/auth/google/redirect', async (route) => {
            const response = await route.fetch({ maxRedirects: 0 });
            askedGoogle = response.headers().location ?? '';
            await route.fulfill({ contentType: 'text/html', body: '<h1>Google</h1>' });
        });

        await page.goto(path);
        await expectAccessible(page, errors);
        await page.getByTestId('google-login').click();

        await expect(page.getByRole('heading', { name: 'Google' })).toBeVisible();
        expect(new URL(askedGoogle).host).toBe('accounts.google.com');
        expect(new URL(askedGoogle).searchParams.get('prompt')).toBe('select_account');
        expect(new URL(askedGoogle).searchParams.get('scope')).toBe('openid email profile');
    });
}

test('privacy and terms: linked from the last step of a Google sign-up', async ({ page }) => {
    await openDateOfBirthStep(page);

    for (const name of ['Privacy', 'Terms']) {
        const link = page.getByRole('link', { name, exact: true });
        await expect(link).toHaveAttribute('href', `/${name.toLowerCase()}`);
        await expect(link).toHaveAttribute('target', '_blank');
    }
});

test('story 0.2: an old Google link goes back to the login page and says why', async ({ page }) => {
    await page.goto('/auth/google/callback?code=old&state=old');

    await expect(page).toHaveURL(/\/login$/);
    await expect(page.getByTestId('status')).toHaveText('That Google login expired. Try again.');
    await expect(page.getByTestId('status')).toBeFocused();

    await page.reload();
    await expect(page.getByTestId('status')).toBeHidden();
});

test('story 0.2: the date of birth step shows who is signing up and is accessible', async ({ page }) => {
    const errors = collectConsoleErrors(page);
    await openDateOfBirthStep(page);

    await expect(page.getByTestId('google-account')).toHaveText('Signing up as Sam Porter (sam@example.test).');
    await expect(page.getByLabel('Keep me logged in')).toBeHidden();
    await expectAccessible(page, errors);
});

test('story 0.2: the date of birth step without a Google login starts over', async ({ page }) => {
    await openDateOfBirthStep(page);

    await page.getByLabel('Date of birth').fill(birthDate(30));
    await page.getByTestId('register-google-submit').click();

    await expect(page).toHaveURL(/\/register$/);
});
