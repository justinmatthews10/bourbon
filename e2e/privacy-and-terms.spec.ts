import { expect, test, type Page } from '@playwright/test';

import { collectConsoleErrors, expectAccessible, expectNoSidewaysScroll, logInAsDemo } from './support';

const pages = [
    { link: 'Privacy', address: '/privacy', heading: 'Privacy' },
    { link: 'Terms', address: '/terms', heading: 'Terms' },
];

async function openEach(page: Page, from: string) {
    for (const { link, address, heading } of pages) {
        await page.goto(from);
        await page.getByRole('link', { name: link, exact: true }).click();
        await expect(page).toHaveURL(address);
        await expect(page.getByRole('heading', { level: 1, name: heading })).toBeVisible();
    }
}

test('privacy and terms: linked from the home page, which says what the app does', async ({ page }) => {
    await openEach(page, '/');
    await page.goto('/');
    await expect(page.getByTestId('welcome')).toContainText('Keep track of the whiskey bottles you own');
});

test('privacy and terms: linked from sign-up, in a new tab, so what was typed stays', async ({ page }) => {
    await page.goto('/register');
    await page.getByLabel('Name', { exact: true }).fill('Sam');
    for (const { link, address, heading } of pages) {
        const opened = page.waitForEvent('popup');
        await page.getByRole('link', { name: link, exact: true }).click();
        const tab = await opened;
        await expect(tab).toHaveURL(address);
        await expect(tab.getByRole('heading', { level: 1, name: heading })).toBeVisible();
        await tab.close();
    }
    await expect(page.getByLabel('Name', { exact: true })).toHaveValue('Sam');
});

test('privacy and terms: linked from the profile, and the name leads back to the stash', async ({ page }) => {
    await logInAsDemo(page);
    await openEach(page, '/profile');
    await page.getByRole('link', { name: 'Bourbon Rack', exact: true }).click();
    await expect(page).toHaveURL('/shelf');
});

for (const { address } of pages)
    for (const colorScheme of ['light', 'dark'] as const)
        test(`privacy and terms: ${address} is accessible in ${colorScheme}, and fits a small phone`, async ({
            page,
        }) => {
            const errors = collectConsoleErrors(page);
            await page.emulateMedia({ colorScheme });
            await page.setViewportSize({ width: 320, height: 700 });
            await page.goto(address);
            await expect(page.getByRole('heading', { level: 1 })).toBeVisible();
            await expectNoSidewaysScroll(page);
            await expectAccessible(page, errors);
        });

test('privacy: says nothing about photos while they are off', async ({ page }) => {
    await page.route('**/privacy', async (route) => {
        const response = await route.fetch();
        const body = (await response.text()).replace(/"photos":\{[^}]*\}/, '"photos":null');
        await route.fulfill({ response, body });
    });
    await page.goto('/privacy');
    await expect(page.getByRole('heading', { level: 1, name: 'Privacy' })).toBeVisible();
    await expect(page.getByRole('article')).not.toContainText('photo');
});

for (const { address } of pages)
    test(`privacy and terms: ${address} shows the contact address as a link`, async ({ page }) => {
        await page.route(`**${address}`, async (route) => {
            const response = await route.fetch();
            const body = (await response.text()).replace('"contact":null', '"contact":"hello@example.test"');
            await route.fulfill({ response, body });
        });
        await page.goto(address);
        await expect(page.getByRole('link', { name: 'hello@example.test' })).toHaveAttribute(
            'href',
            'mailto:hello@example.test',
        );
        await expect(page.getByTestId('no-contact')).toHaveCount(0);
    });
