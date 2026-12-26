import { randomUUID } from 'node:crypto';
import AxeBuilder from '@axe-core/playwright';
import { expect, type Page } from '@playwright/test';

// Mid-January, so the age is unambiguous whatever today's date or time zone is.
export const birthDate = (yearsAgo: number) => `${new Date().getUTCFullYear() - yearsAgo}-01-15`;

export function newAccount() {
    const id = randomUUID();

    return { name: 'Sam Taster', email: `e2e-${id}@example.com`, password: `quiet barrel river lantern ${id}` };
}

export async function fillSignUp(page: Page, account: ReturnType<typeof newAccount>, dateOfBirth = birthDate(30)) {
    await page.goto('/register');
    await page.getByLabel('Name', { exact: true }).fill(account.name);
    await page.getByLabel('Email', { exact: true }).fill(account.email);
    await page.getByLabel('Date of birth').fill(dateOfBirth);
    await page.getByLabel('Password', { exact: true }).fill(account.password);
}

export async function signUp(page: Page, account: ReturnType<typeof newAccount>, dateOfBirth?: string) {
    await fillSignUp(page, account, dateOfBirth);
    await page.getByTestId('register-submit').click();
}

/** Uses a seeded account (.env.example), so it doesn't count against the sign-up limit. */
export async function logInAsDemo(page: Page) {
    await page.goto('/login');
    await page.getByLabel('Email', { exact: true }).fill('demo2@example.test');
    await page.getByLabel('Password', { exact: true }).fill('password');
    await page.getByTestId('login-submit').click();
    await expect(page.getByTestId('user-name')).toBeVisible();
}

export function collectConsoleErrors(page: Page) {
    const errors: string[] = [];
    page.on('console', (msg) => {
        if (msg.type() === 'error') errors.push(msg.text());
    });

    return errors;
}

export async function expectAccessible(page: Page, errors: string[]) {
    await page.waitForLoadState('networkidle');
    // Before axe runs: it fetches stylesheets itself, which our security policy can block.
    expect(errors).toEqual([]);

    // A color halfway through a fade isn't one anyone reads.
    await page.evaluate(() => Promise.allSettled(document.getAnimations().map((animation) => animation.finished)));

    const results = await new AxeBuilder({ page }).withTags(['wcag2a', 'wcag2aa', 'wcag22aa']).analyze();
    expect(results.violations).toEqual([]);
}
