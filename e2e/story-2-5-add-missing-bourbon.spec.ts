import { randomUUID } from 'node:crypto';
import { expect, test, type Page } from '@playwright/test';

import {
    collectConsoleErrors,
    expectAccessible,
    expectNoSidewaysScroll,
    logInAsDemo,
    newAccount,
    signUp,
} from './support';

const SAMPLE = 'Lantern Moth Barrel Proof';

const field = (page: Page, label: string) => page.getByLabel(label, { exact: true });
const send = (page: Page) => page.getByTestId('suggestion-submit');

/** A new person each time, so nobody else's catalog changes while the other tests run. */
async function signUpNew(page: Page) {
    await signUp(page, newAccount());
    await expect(page.getByTestId('user-name')).toBeVisible();
}

async function fillIn(page: Page, name: string, brand = name) {
    await field(page, 'Name').fill(name);
    await field(page, 'Brand').fill(brand);
    await field(page, 'Distillery').fill('Made-Up Hollow');
    await field(page, 'Proof').fill('95.5');
}

test('story 2.5: from no match to a page only the sender can open', async ({ page, browser }) => {
    const errors = collectConsoleErrors(page);
    const name = `Zinc & Heron ${randomUUID().slice(0, 8)}`;
    await signUpNew(page);

    await test.step('the search text carries over', async () => {
        await page.goto('/catalog');
        await page.getByRole('searchbox').fill(name);
        await page.getByTestId('no-results').getByRole('link', { name: 'Add this bourbon' }).click();
        await expect(page.getByRole('heading', { level: 1, name: 'Add a missing bourbon' })).toBeVisible();
        await expect(field(page, 'Name')).toHaveValue(name);
    });

    await test.step('a mistake is shown next to its field and keeps the rest', async () => {
        await fillIn(page, name);
        await field(page, 'Proof').fill('79');
        await send(page).click();
        await expect(page.getByTestId('proof-error')).toHaveText('Bourbon is bottled at 80 proof or higher.');
        await expect(field(page, 'Proof')).toBeFocused();
        await expect(field(page, 'Brand')).toHaveValue(name);
    });

    await test.step('send it', async () => {
        await field(page, 'Proof').fill('95.5');
        await send(page).click();
        await expect(page.getByRole('heading', { level: 1, name })).toBeVisible();
        await expect(page.getByTestId('status')).toContainText('is sent for review');
        await expect(page.getByTestId('review-notice')).toContainText('Pending review');
        await expect(page.getByTestId('releases')).toHaveCount(0);
        expect(errors).toEqual([]);
    });

    await test.step('nobody else can open or find it', async () => {
        const context = await browser.newContext();
        const other = await context.newPage();
        await logInAsDemo(other);
        expect((await other.goto(page.url()))?.status()).toBe(404);
        await other.goto(`/catalog?q=${encodeURIComponent(name)}`);
        await expect(other.getByTestId('no-results')).toBeVisible();
        await context.close();
    });
});

test('story 2.5: one that looks the same is shown first', async ({ page }) => {
    await signUpNew(page);
    await page.goto('/catalog');
    await page.getByRole('link', { name: 'Add a missing bourbon' }).click();
    await fillIn(page, SAMPLE, 'Lantern Moth');
    await send(page).click();

    const matches = page.getByTestId('matches');
    await expect(matches).toBeFocused();
    await expect(matches).toBeInViewport();
    await expect(matches).toContainText('118.6 proof · 10 years');
    await expect(field(page, 'Distillery')).toHaveValue('Made-Up Hollow');
    const link = matches.getByRole('link', { name: SAMPLE });
    const [opened] = await Promise.all([page.waitForEvent('popup'), link.click()]);
    await expect(opened.getByRole('heading', { level: 1, name: SAMPLE })).toBeVisible();
    await opened.close();

    await expect(send(page)).toHaveText('Mine is a different one, send it');
    await send(page).click();
    await expect(page.getByTestId('review-notice')).toContainText('Pending review');
});

test('story 2.5: sending several at the same moment adds one', async ({ page }) => {
    const name = `Zinc Egret ${randomUUID().slice(0, 8)}`;
    await signUpNew(page);
    await page.goto('/suggestions/create');

    const statuses = await page.evaluate(async (name) => {
        const body = JSON.stringify({ name, brand: name, distillery_name: 'Made-Up Hollow', proof: '90' });
        const post = () =>
            fetch('/suggestions', { method: 'POST', headers: { 'content-type': 'application/json' }, body });

        return (await Promise.all(Array.from({ length: 6 }, post))).map((response) => response.status);
    }, name);
    expect(statuses).toEqual(Array(6).fill(200));

    await page.goto(`/catalog?q=${encodeURIComponent(name)}`);
    await expect(page.getByTestId('result')).toHaveCount(1);
});

test('story 2.5: the form is accessible in light and dark, and fits the narrowest phone', async ({ page }) => {
    const errors = collectConsoleErrors(page);
    await signUpNew(page);
    for (const colorScheme of ['light', 'dark'] as const) {
        await page.emulateMedia({ colorScheme });
        await page.goto('/suggestions/create');
        await expectAccessible(page, errors);
        await fillIn(page, SAMPLE, 'Lantern Moth');
        await send(page).click();
        await expect(page.getByTestId('matches')).toBeVisible();
        await expectAccessible(page, errors);
        await page.goto('/catalog?q=zzz');
        await expectAccessible(page, errors);
    }

    await page.setViewportSize({ width: 320, height: 640 });
    await expect(page.getByTestId('no-results')).toBeVisible();
    await expectNoSidewaysScroll(page);
    await page.goto('/catalog');
    const link = await page.getByRole('link', { name: 'Add a missing bourbon' }).boundingBox();
    expect(link!.height).toBeGreaterThanOrEqual(44);
    await expectNoSidewaysScroll(page);

    await page.goto(`/suggestions/create?name=${'Z'.repeat(100)}`);
    await fillIn(page, SAMPLE, 'Lantern Moth');
    await send(page).click();
    await expect(page.getByTestId('matches')).toBeVisible();
    await expectNoSidewaysScroll(page);
    const match = await page.getByTestId('matches').getByRole('link').boundingBox();
    expect(match!.height).toBeGreaterThanOrEqual(44);
    await expect(page.getByTestId('tab-bar')).not.toBeInViewport();
});
