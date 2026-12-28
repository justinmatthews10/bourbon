import { expect, test } from '@playwright/test';

import { signUpWithUsername, sql } from './friends-support';

test("story 8.1 regression: a form left open elsewhere doesn't turn sharing on again", async ({ page, context }) => {
    const { email, username } = await signUpWithUsername(page);
    const stored = () =>
        sql("select username, shares_stash, shares_wishlist, shares_notes from users where email = :'email'", {
            email,
        });
    const old = await context.newPage();
    await old.goto('/profile');
    await expect(old.getByLabel('Your stash', { exact: true })).toBeChecked();

    await page.goto('/profile');
    await page.getByLabel('Your stash', { exact: true }).uncheck();
    await page.getByTestId('friend-settings-submit').click();
    await expect(page.getByTestId('status')).toContainText('saved');
    expect(stored()).toBe(`${username}|f|t|f`);

    await old.getByLabel('Username', { exact: true }).fill(`${username}_2`);
    await old.getByLabel('Your written notes', { exact: true }).check();
    await old.getByTestId('friend-settings-submit').click();
    await expect(old.getByTestId('status')).toContainText('saved');
    expect(stored()).toBe(`${username}_2|f|t|t`);
    await expect(old.getByLabel('Your stash', { exact: true })).not.toBeChecked();

    // A username that was removed doesn't come back either. The first page still has the one from before.
    sql("update users set username = null where email = :'email'", { email });
    await page.getByLabel('Your written notes', { exact: true }).check();
    await page.getByTestId('friend-settings-submit').click();
    await expect(page.getByLabel('Username', { exact: true })).toHaveValue('');
    expect(stored()).toBe('|f|t|t');
});
