import { expect, test, type Page } from '@playwright/test';

import { another, befriend, signUpWithUsername, sql, userId } from './friends-support';
import { addBottles, openBourbon, rate } from './support';

const WHISKEY = 'Sleepy Anvil Bonded';

const unfriend = (one: string, other: string) =>
    sql(
        `delete from friendships using users one, users other where one.email = :'one' and other.email = :'other'
        and low_user_id = least(one.id, other.id) and high_user_id = greatest(one.id, other.id)`,
        { one, other },
    );

/** Me on `page`, and a friend called Fred Former who owns and rated a whiskey, and shares their note. */
async function withFriend(page: Page) {
    const me = await signUpWithUsername(page);
    const { page: elsewhere, ...friend } = await another(page.context().browser()!);
    sql("update users set name = 'Fred Former', shares_notes = true where email = :'email'", { email: friend.email });
    await openBourbon(elsewhere, WHISKEY);
    await addBottles(elsewhere);
    await rate(elsewhere, 4.5);
    sql("update tastings set nose = 'Freds private words' where user_id = :'id'", { id: userId(friend.email) });
    befriend(me.email, friend.email);
    await elsewhere.context().close();

    return { me, friend, path: `/friends/${userId(friend.email)}` };
}

/** On Friends, with a neutral message and nothing of theirs. */
async function expectLeft(page: Page) {
    await expect(page).toHaveURL(/\/friends$/);
    await expect(page.getByTestId('status')).toHaveText("That page isn't there for you anymore.");
    await expect(page.getByTestId('request-problem').filter({ hasText: /./ })).toHaveCount(0);
    await expect(page.locator('body')).not.toContainText(WHISKEY);
    await expect(page.locator('body')).not.toContainText('Fred Former');
}

/** Opens a page, leaves it with a full page load, and waits until the browser has stored it. */
async function openAndLeave(page: Page, path: string, shows: string) {
    await page.goto(path);
    await expect(page.getByRole('main')).toContainText(shows);
    await page.waitForLoadState('networkidle');
    await page.goto('/catalog');
    await page.waitForLoadState('networkidle');
}

/** Goes Back, and gives the server's answer to the page load that causes. */
async function back(page: Page, path: string) {
    const answered = page.waitForResponse((response) => new URL(response.url()).pathname === path);
    await page.goBack();
    const status = (await answered).status();
    await page.waitForLoadState('networkidle');

    return status;
}

test('story 8.3 regression: Back to a former friend loads the page again, and shows none of their stash', async ({
    page,
}) => {
    const { me, friend, path } = await withFriend(page);
    await openAndLeave(page, path, WHISKEY);
    unfriend(me.email, friend.email);
    expect(await back(page, path)).toBe(404);
    await expectLeft(page);
});

test('story 8.3 regression: Back inside the app shows none of their stash either', async ({ page }) => {
    const { me, friend, path } = await withFriend(page);
    await page.goto(path);
    await expect(page.getByRole('main')).toContainText(WHISKEY);
    await page.getByRole('link', { name: 'Catalog', exact: true }).click();
    await expect(page.getByRole('heading', { level: 1, name: 'Catalog' })).toBeVisible();
    unfriend(me.email, friend.email);
    await page.goBack();
    await expectLeft(page);
});

test('story 8.3 regression: Back to the feed after being removed shows no news of theirs', async ({ page }) => {
    const { me, friend } = await withFriend(page);
    await openAndLeave(page, '/friends', 'Fred Former');
    unfriend(me.email, friend.email);
    expect(await back(page, '/friends')).toBe(200);
    await expect(page.locator('body')).not.toContainText('Fred Former');
});

test('story 8.3 regression: Back to a whiskey after a friend stopped sharing notes shows no note', async ({ page }) => {
    const { friend } = await withFriend(page);
    await openBourbon(page, WHISKEY);
    const path = new URL(page.url()).pathname;
    await openAndLeave(page, path, 'Freds private words');
    sql("update users set shares_notes = false where email = :'email'", { email: friend.email });
    expect(await back(page, path)).toBe(200);
    await expect(page.locator('body')).not.toContainText('Freds private words');
});

test('story 8.3 regression: a tap on the open page of a former friend says how it is, and their stash is gone', async ({
    page,
}) => {
    const { me, friend, path } = await withFriend(page);
    await page.goto(path);
    await expect(page.getByTestId('shelf-row')).toContainText(WHISKEY);
    unfriend(me.email, friend.email);
    const answered = page.waitForResponse((response) => response.url().includes('tab=tasted'));
    await page.getByRole('link', { name: /^Tasted/ }).click();
    expect((await answered).status()).toBe(404);
    await expectLeft(page);
});

test('story 8.3 regression: a former friend’s name on an open Friends page says how it is', async ({ page }) => {
    const { me, friend } = await withFriend(page);
    await page.goto('/friends');
    unfriend(me.email, friend.email);
    const answered = page.waitForResponse((response) => response.url().includes('/friends/'));
    await page.getByTestId('friend').getByRole('link', { name: 'Fred Former' }).click();
    expect((await answered).status()).toBe(404);
    await expectLeft(page);
});
