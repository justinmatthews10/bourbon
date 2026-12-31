import { expect, test } from '@playwright/test';

import { another, befriend, signUpWithUsername, sql } from './friends-support';
import { collectConsoleErrors, expectAccessible, expectNoSidewaysScroll } from './support';

test('story 8.9: what friends see is on one page, and each part is saved by itself', async ({ page, browser }) => {
    const errors = collectConsoleErrors(page);
    const { email, username } = await signUpWithUsername(page);
    const stored = () =>
        sql("select username, shares_stash, shares_wishlist, shares_notes from users where email = :'email'", {
            email,
        });
    await page.goto('/friends');
    await page.getByRole('link', { name: 'What friends see' }).click();
    await expect(page.getByRole('heading', { level: 1, name: 'What friends see' })).toBeVisible();
    await expect(page.getByRole('main')).toContainText('What you own or tasted, with your stars, flavors and stats.');
    for (const text of ['Prices', 'your own values', 'stores', 'finished bottles', 'photos', 'email', 'birth'])
        await expect(page.getByTestId('never-shown')).toContainText(text);
    await expect(page.getByTestId('blocked')).toHaveCount(0);

    await test.step('a tap anywhere on its row turns a switch', async () => {
        const text = (await page.getByText("Whiskeys you're looking for.").boundingBox())!;
        await page.mouse.click(text.x + text.width / 2, text.y + text.height / 2);
        await expect(page.getByRole('checkbox', { name: 'Your wishlist' })).not.toBeChecked();
        await page.getByTestId('friend-settings-submit').click();
        await expect(page.getByTestId('status')).toBeFocused();
        expect(stored()).toBe(`${username}|t|f|f`);
    });

    await test.step('a taken username says so, and Cancel keeps the old one', async () => {
        const other = await another(browser);
        await other.page.context().close();
        const change = page.getByRole('button', { name: 'Change your username' });
        await change.click();
        const field = page.getByLabel('Username', { exact: true });
        await expect(field).toBeFocused();
        await field.fill(other.username.toUpperCase());
        await page.getByTestId('username-form-submit').click();
        await expect(page.getByTestId('username-error')).toHaveText('That username is taken. Try another.');
        await expect(field).toBeFocused();
        for (const colorScheme of ['light', 'dark'] as const) {
            await page.emulateMedia({ colorScheme });
            await expectAccessible(page, errors);
        }
        await page.getByRole('button', { name: 'Cancel' }).click();
        await expect(field).toHaveCount(0);
        await expect(change).toBeFocused();
        expect(stored()).toBe(`${username}|t|f|f`);
    });

    await test.step('a switch that isn’t saved asks before the preview, which goes by the saved ones', async () => {
        const stash = page.getByRole('checkbox', { name: 'Your stash' });
        const preview = page.getByRole('link', { name: 'See your page as a friend' });
        await stash.click();
        page.once('dialog', async (dialog) => {
            expect(dialog.message()).toBe('Leave without saving? Your friends still see what they saw before.');
            await dialog.dismiss();
        });
        await preview.click();
        await expect(page).toHaveURL('/friends/sharing');
        await expect(stash).not.toBeChecked();
        // Back as it was: nothing to ask. The last step opens the preview.
        await stash.click();
        await expect(stash).toBeChecked();
    });

    const size = page.viewportSize()!;
    await page.setViewportSize({ width: 320, height: 640 });
    await expectNoSidewaysScroll(page);
    await page.setViewportSize(size);
    await page.getByRole('link', { name: 'See your page as a friend' }).click();
    await expect(page).toHaveURL('/friends/preview');
});

test('story 8.9: a switch counts for a friend the next time they look', async ({ page, browser }) => {
    const me = await signUpWithUsername(page);
    const other = await another(browser);
    befriend(me.email, other.email);
    const hint = other.page.getByTestId('friend-hint');
    await other.page.goto('/friends');
    await expect(hint).toHaveText('0 owned');

    await page.goto('/friends/sharing');
    await page.getByRole('checkbox', { name: 'Your stash' }).uncheck();
    await page.getByTestId('friend-settings-submit').click();
    await expect(page.getByTestId('status')).toContainText('saved');
    await other.page.reload();
    await expect(hint).toHaveText('Shares a wishlist only');
    await other.page.context().close();
});
