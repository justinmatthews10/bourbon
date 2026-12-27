import { execFileSync } from 'node:child_process';
import { randomUUID } from 'node:crypto';
import { mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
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

/** The seeded accounts (.env.example) all have the password "password". */
export async function logIn(page: Page, email: string, password = 'password') {
    await page.goto('/login');
    await page.getByLabel('Email', { exact: true }).fill(email);
    await page.getByLabel('Password', { exact: true }).fill(password);
    await page.getByTestId('login-submit').click();
    await expect(page.getByTestId('user-name')).toBeVisible();
}

/** Uses a seeded account, so it doesn't count against the sign-up limit. */
export const logInAsDemo = (page: Page) => logIn(page, 'demo2@example.test');

/** Nothing may be wider than the screen, down to the narrowest phone. */
export async function expectNoSidewaysScroll(page: Page) {
    // Not window.innerWidth: a phone widens it to fit a page that's too wide.
    const width = await page.evaluate(() => document.documentElement.scrollWidth);
    expect(width).toBeLessThanOrEqual(page.viewportSize()!.width);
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

    // On its way down, the tab bar at the bottom of small screens covers part of whatever is behind it. At the end of the
    // page it covers nothing, so there every button counts at its full size.
    await page.evaluate(() => window.scrollTo({ top: document.documentElement.scrollHeight, behavior: 'instant' }));

    const results = await new AxeBuilder({ page }).withTags(['wcag2a', 'wcag2aa', 'wcag22aa']).analyze();
    expect(results.violations).toEqual([]);
}

/** Puts made-up bourbons in the review queue, each test its own, so tests running side by side don't touch each other's. */
export function importDrafts(drafts: { name: string; brand: string; [field: string]: unknown }[]) {
    const folder = mkdtempSync(join(tmpdir(), 'bourbon-drafts-'));
    try {
        for (const draft of drafts) {
            const entry = {
                distillery: 'Made-Up Hollow Distillery',
                styles: ['bourbon'],
                proof: 90,
                age: 'NAS',
                mashbill: 'undisclosed',
                price_range: '$$',
                description: 'A made-up bourbon for a browser test.',
                sources: ['https://made-up.example/bourbon'],
                ...draft,
            };
            writeFileSync(join(folder, `${randomUUID()}.json`), JSON.stringify(entry));
        }
        execFileSync('cargo', ['run', '--quiet', '--', 'catalog:import', folder], {
            env: { ...process.env, DATABASE_URL: process.env.E2E_DATABASE_URL },
            stdio: 'pipe',
        });
    } finally {
        rmSync(folder, { recursive: true });
    }
}

/** Finds a waiting bourbon in the review queue and opens it. */
export async function openEntry(page: Page, name: string) {
    const entry = page.getByRole('link', { name, exact: true });
    // It can be on a later page, and the pages shift while other tests add and approve entries. So start over if missed.
    await expect(async () => {
        for (let number = 1; ; number++) {
            await page.goto(`/admin/catalog?page=${number}`);
            await expect(page.getByRole('heading', { level: 1 })).toBeVisible();
            if (await entry.isVisible()) return;
            expect(await page.getByRole('link', { name: 'Next', exact: true }).isVisible()).toBe(true);
        }
    }).toPass();
    await entry.click();
    await expect(page.getByRole('heading', { level: 1 })).toHaveText(name);
}

/** A new person each time, so no other test's shelf gets in the way. */
export async function signUpNew(page: Page, account = newAccount()) {
    await signUp(page, account);
    await expect(page.getByTestId('user-name')).toBeVisible();
}

/** Opens the page of a seeded bourbon. */
export async function openBourbon(page: Page, name: string) {
    await page.goto(`/catalog?q=${encodeURIComponent(name)}`);
    await page.getByTestId('result').filter({ hasText: name }).first().click();
    await expect(page.getByRole('heading', { level: 1, name })).toBeVisible();
}
