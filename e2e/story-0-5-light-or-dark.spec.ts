import { expect, test, type Page } from '@playwright/test';

import { collectConsoleErrors, expectAccessible, expectNoSidewaysScroll, logInAsDemo, logOut } from './support';

const PARCHMENT = 'oklch(0.95 0.022 85)';
const CELLAR = 'oklch(0.17 0.012 60)';

const expectColors = (page: Page, background: string) =>
    expect(page.locator('body')).toHaveCSS('background-color', background);
const choice = (page: Page, name: string) =>
    page.getByRole('group', { name: 'Light or dark' }).getByRole('button', { name });

test('story 0.5: choose light or dark, whatever the device says, and it stays', async ({ page }) => {
    const errors = collectConsoleErrors(page);
    await page.emulateMedia({ colorScheme: 'light' });
    await logInAsDemo(page);
    await page.goto('/profile');
    await expect(choice(page, 'Same as device')).toHaveAttribute('aria-pressed', 'true');
    await expectColors(page, PARCHMENT);

    await test.step('dark on a light device', async () => {
        await choice(page, 'Dark').click();
        await expect(choice(page, 'Dark')).toHaveAttribute('aria-pressed', 'true');
        await expect(choice(page, 'Same as device')).toHaveAttribute('aria-pressed', 'false');
        await expectColors(page, CELLAR);
        await expectAccessible(page, errors);

        await page.goto('/shelf');
        await expectColors(page, CELLAR);
        await expectAccessible(page, errors);
    });

    await test.step('light on a dark device', async () => {
        await page.goto('/profile');
        await expect(choice(page, 'Dark')).toHaveAttribute('aria-pressed', 'true');
        await page.emulateMedia({ colorScheme: 'dark' });
        await choice(page, 'Light').click();
        await expectColors(page, PARCHMENT);
        await expectAccessible(page, errors);

        await page.goto('/shelf');
        await expectColors(page, PARCHMENT);
        await expectAccessible(page, errors);
    });

    await test.step('it stays after logging out', async () => {
        await logOut(page);
        await expect(page.getByTestId('welcome')).toBeVisible();
        await page.goto('/login');
        await expectColors(page, PARCHMENT);
    });

    await test.step('back to what the device says', async () => {
        await logInAsDemo(page);
        await page.goto('/profile');
        await choice(page, 'Same as device').click();
        await expectColors(page, CELLAR);
        await page.reload();
        await expect(choice(page, 'Same as device')).toHaveAttribute('aria-pressed', 'true');
        await expectColors(page, CELLAR);
        await page.emulateMedia({ colorScheme: 'light' });
        await expectColors(page, PARCHMENT);
    });
});

test('story 0.5: choosing dark looks the same as a dark device', async ({ page }) => {
    await page.emulateMedia({ colorScheme: 'dark' });
    await logInAsDemo(page);
    for (const path of ['/profile', '/shelf', '/catalog']) {
        await page.goto(path);
        const colors = () =>
            page.evaluate(() =>
                [...document.querySelectorAll('body, body *:not([aria-pressed])')].map((element) => {
                    const { color, backgroundColor, borderColor, colorScheme } = getComputedStyle(element);
                    return [color, backgroundColor, borderColor, colorScheme].join(' ');
                }),
            );
        const byDevice = await colors();
        await page.emulateMedia({ colorScheme: 'light' });
        await page.evaluate(() => document.documentElement.classList.add('dark'));
        await page.evaluate(() => Promise.allSettled(document.getAnimations().map(({ finished }) => finished)));
        expect(await colors()).toEqual(byDevice);
        await page.emulateMedia({ colorScheme: 'dark' });
    }
});

test('story 0.5: the switch fits the narrowest phone, with room to tap', async ({ page }) => {
    await page.setViewportSize({ width: 320, height: 640 });
    await logInAsDemo(page);
    await page.goto('/profile');
    await expectNoSidewaysScroll(page);
    for (const name of ['Same as device', 'Light', 'Dark'])
        expect((await choice(page, name).boundingBox())!.height).toBeGreaterThanOrEqual(44);
});
