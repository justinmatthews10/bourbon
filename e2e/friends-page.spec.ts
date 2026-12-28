import { expect, test } from '@playwright/test';

import { anotherPhone, befriend, signUpWithUsername } from './friends-support';
import { collectConsoleErrors, expectAccessible, expectNoSidewaysScroll, logInAsDemo } from './support';

test('friends: a place in the navigation, and empty at first', async ({ page }) => {
    const errors = collectConsoleErrors(page);
    await logInAsDemo(page);
    const nav = page.getByRole('navigation', { name: 'Main' });
    await expect(nav.getByRole('link')).toHaveText(['Stash', 'Catalog', 'Friends', 'Stats', 'For you']);
    await nav.getByRole('link', { name: 'Friends', exact: true }).click();

    await expect(page.getByRole('heading', { level: 1, name: 'Friends' })).toBeVisible();
    await expect(page.getByTestId('friends-empty')).toContainText('No friends here yet.');
    await expect(nav.locator('[aria-current]')).toHaveText('Friends');
    for (const colorScheme of ['light', 'dark'] as const) {
        await page.emulateMedia({ colorScheme });
        await expectAccessible(page, errors);
    }
    await page.setViewportSize({ width: 320, height: 640 });
    await expectNoSidewaysScroll(page);
});

test('friends: with a friend the page is no longer empty', async ({ page, browser }) => {
    const me = await signUpWithUsername(page);
    const other = await anotherPhone(browser);
    const friend = await signUpWithUsername(other);
    await page.goto('/friends');
    await expect(page.getByTestId('friends-empty')).toBeVisible();

    befriend(friend.email, me.email);
    for (const person of [page, other]) {
        await person.goto('/friends');
        await expect(person.getByRole('heading', { level: 1, name: 'Friends' })).toBeVisible();
        await expect(person.getByTestId('friends-empty')).toHaveCount(0);
    }
    await other.context().close();
});
