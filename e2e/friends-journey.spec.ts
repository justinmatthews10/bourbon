import { expect, test } from '@playwright/test';

import { another, newUsername } from './friends-support';
import { addBottles, collectConsoleErrors, fillSignUp, newAccount, openBourbon, rate } from './support';

test('friends: from a share link, as someone new, to seeing each other’s stash', async ({ page, browser }) => {
    const errors = collectConsoleErrors(page);
    const inviter = await another(browser);
    await openBourbon(inviter.page, 'Sleepy Anvil Bonded');
    await addBottles(inviter.page, 2);
    await rate(inviter.page, 4.5);
    await inviter.page.goto('/friends');
    // No share menu, and a clipboard that says no, so the page shows the link itself.
    await inviter.page.evaluate(() => {
        delete (Navigator.prototype as { share?: unknown }).share;
        Object.defineProperty(navigator, 'clipboard', { value: undefined, configurable: true });
    });
    await inviter.page.getByTestId('share').click();
    const link = (await inviter.page.getByTestId('share-link').innerText()).trim();
    expect(link).toMatch(new RegExp(`/add/${inviter.username}$`));

    await page.goto(new URL(link).pathname);
    await expect(page).toHaveURL(/\/login$/);
    const me = { ...newAccount(), name: 'Alex Newcomer' };
    await fillSignUp(page, me);
    await page.getByTestId('register-submit').click();
    await expect(page).toHaveURL(new RegExp(`/add/${inviter.username}$`));

    await expect(page.getByTestId('ask')).toHaveCount(0);
    const username = newUsername();
    await page.getByLabel('Username', { exact: true }).fill(username);
    await page.getByTestId('friend-settings-submit').click();
    await expect(page).toHaveURL(new RegExp(`/add/${inviter.username}$`));
    await page.getByTestId('ask').click();
    await expect(page.getByTestId('person')).toContainText('Requested');

    // Nothing to see before the other one agreed. The link still has their username, and never their name.
    await expect(page.getByRole('main')).not.toContainText('Sam Taster');

    await inviter.page.goto('/friends');
    await expect(inviter.page.getByTestId('request')).toContainText(username);
    await inviter.page.getByRole('button', { name: 'Accept Alex Newcomer' }).click();
    await expect(inviter.page.getByTestId('status')).toHaveText('You and Alex Newcomer are friends now.');

    await page.goto('/friends');
    const card = page.getByTestId('friend');
    await expect(card.getByRole('img', { name: 'Sleepy Anvil Bonded', exact: true })).toBeVisible();
    await expect(card).toContainText('1 owned · 1 new to you');
    await card.getByRole('link', { name: 'Sam Taster' }).click();
    await expect(page.getByRole('heading', { level: 1 })).toContainText('Sam Taster');
    await expect(page.getByTestId('shelf-row')).toContainText('Sleepy Anvil Bonded');
    await expect(page.getByTestId('shelf-row')).toContainText('2 sealed');
    await expect(page.getByTestId('shelf-row')).toContainText('4.5 of 5 stars');

    await openBourbon(page, 'Sleepy Anvil Bonded');
    await expect(page.getByRole('main')).toContainText('Sam Taster');
    expect(errors).toEqual([]);
    await inviter.page.context().close();
});
