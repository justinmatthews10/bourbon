import { randomUUID } from 'node:crypto';
import AxeBuilder from '@axe-core/playwright';
import { expect, test, type Page } from '@playwright/test';

// Mid-January, so the age is unambiguous whatever today's date or time zone is.
const birthDate = (yearsAgo: number) => `${new Date().getUTCFullYear() - yearsAgo}-01-15`;

function newAccount() {
    const id = randomUUID();

    return { name: 'Sam Taster', email: `e2e-${id}@example.com`, password: `quiet barrel river lantern ${id}` };
}

async function signUp(page: Page, account: ReturnType<typeof newAccount>, dateOfBirth = birthDate(30)) {
    await page.goto('/register');
    await page.getByLabel('Name', { exact: true }).fill(account.name);
    await page.getByLabel('Email', { exact: true }).fill(account.email);
    await page.getByLabel('Date of birth').fill(dateOfBirth);
    await page.getByLabel('Password', { exact: true }).fill(account.password);
    await page.getByTestId('register-submit').click();
}

function collectConsoleErrors(page: Page) {
    const errors: string[] = [];
    page.on('console', (msg) => {
        if (msg.type() === 'error') errors.push(msg.text());
    });

    return errors;
}

async function expectAccessible(page: Page, errors: string[]) {
    await page.waitForLoadState('networkidle');
    // Before axe runs: it fetches the font stylesheet itself, which our security policy rightly blocks.
    expect(errors).toEqual([]);

    const results = await new AxeBuilder({ page }).withTags(['wcag2a', 'wcag2aa', 'wcag22aa']).analyze();
    expect(results.violations).toEqual([]);
}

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
