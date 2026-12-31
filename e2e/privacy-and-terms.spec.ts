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

test('story_8_1_privacy_page_says_what_friends_see', async ({ page }) => {
    await page.goto('/privacy');
    const part = (title: string) =>
        page.locator('section').filter({ has: page.getByRole('heading', { level: 2, name: title, exact: true }) });

    await expect(page.getByRole('article')).toContainText('Last updated December 31, 2026');
    for (const text of [
        'a username if you pick one',
        'requests you sent or got, also declined ones',
        'who you blocked',
        'your own value if you add one',
    ])
        await expect(part('What we keep')).toContainText(text);

    const friends = part('What friends can see');
    for (const text of [
        'Always: your name and username',
        'Your stash, unless you turn it off',
        'stats made from those',
        'only if you turn them on',
    ])
        await expect(friends).toContainText(text);
    const never = friends.getByRole('listitem').filter({ hasText: 'Never:' });
    for (const text of [
        'prices',
        'your own value for a bottle',
        'stores',
        'bought, opened or finished',
        'finished bottles',
        'photos',
        'email',
        'birth',
    ])
        await expect(never).toContainText(text);
    await expect(friends).toContainText('You choose what friends see on the page “What friends see”');
    await expect(friends).toContainText("We don't tell people that you declined, removed or blocked them.");
    await expect(part('Who can see it')).toContainText('Nobody else who uses Bourbon Rack can see your stash');
    await expect(part('How long we keep it')).toContainText('We keep a request you declined');
    await expect(part('Download, change or delete it')).toContainText('your username, friends, requests and blocks');

    await page.goto('/terms');
    await expect(page.getByRole('article')).toContainText('Last updated December 28, 2026');
    await expect(part('Friends')).toContainText('You choose who your friends are and what they see.');

    await logInAsDemo(page);
    await page.goto('/profile');
    await expect(part('Download your data')).toContainText(
        'your friends, requests and blocks, what you let friends see',
    );
    await part('Download your data').getByRole('link', { name: 'privacy page' }).click();
    await expect(page).toHaveURL('/privacy');
});
