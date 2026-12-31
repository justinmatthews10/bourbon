import { expect, test, type Page } from '@playwright/test';

import { another, signUpWithUsername, sql } from './friends-support';
import { collectConsoleErrors, expectAccessible, expectNoSidewaysScroll } from './support';

const waiting = (page: Page) => page.getByTestId('sent-request');

async function ask(page: Page, username: string) {
    await page.goto(`/add/${username}`);
    await page.getByTestId('ask').click();
    await expect(page.getByTestId('person')).toContainText('Requested');
}

test('story 8.8: whom I asked is listed, someone who said no looks the same, and I can take it back', async ({
    page,
    browser,
}) => {
    const errors = collectConsoleErrors(page);
    await signUpWithUsername(page);
    const first = await another(browser);
    const second = await another(browser);
    await page.goto('/friends');
    await page.getByRole('link', { name: 'Search for a username' }).click();
    await expect(page).toHaveURL('/friends/find');
    await expect(page.getByLabel('Username', { exact: true })).toBeFocused();
    await expect(page.getByTestId('waiting')).toHaveCount(0);

    await ask(page, first.username);
    await ask(page, second.username);
    await page.goto('/friends/find');
    await expect(waiting(page)).toHaveText([`@${second.username}Take back`, `@${first.username}Take back`]);
    const before = await page.getByRole('main').innerHTML();

    await first.page.goto('/friends');
    await first.page.getByRole('button', { name: 'Decline Sam Taster' }).click();
    await expect(first.page.getByTestId('status')).toHaveText("Declined. They aren't told.");
    await page.reload();
    await expect(waiting(page)).toHaveCount(2);
    expect(await page.getByRole('main').innerHTML()).toBe(before);

    for (const colorScheme of ['light', 'dark'] as const) {
        await page.emulateMedia({ colorScheme });
        await expectAccessible(page, errors);
    }
    const size = page.viewportSize()!;
    await page.setViewportSize({ width: 320, height: 640 });
    await expectNoSidewaysScroll(page);
    await page.setViewportSize(size);

    for (const username of [first.username, second.username]) {
        await page.getByRole('button', { name: `Take back your request to @${username}` }).click();
        await expect(waiting(page).filter({ hasText: username })).toHaveCount(0);
        await expect(page.getByTestId('status')).toHaveText('Your request is taken back. You can ask again.');
        await expect(page.getByTestId('status')).toBeFocused();
    }
    await expect(page.getByTestId('waiting')).toHaveCount(0);
    for (const { page: elsewhere } of [first, second]) await elsewhere.context().close();
});

test('story 8.8: without a username, the page says to pick one first', async ({ page, browser }) => {
    const errors = collectConsoleErrors(page);
    const { email } = await signUpWithUsername(page);
    const other = await another(browser);
    await ask(page, other.username);
    sql("update users set username = null where email = :'email'", { email });
    await page.goto('/friends/find');
    await expect(page.getByTestId('share')).toHaveCount(0);
    // It was sent before that, so it can still be taken back.
    await expect(waiting(page)).toHaveCount(1);
    await expectAccessible(page, errors);
    await page.getByTestId('pick-first').getByRole('link').click();
    await expect(page.getByRole('heading', { name: 'Pick a username' })).toBeVisible();
    await expect(page.getByRole('link', { name: 'Add friend' })).toHaveCount(0);
    await other.page.context().close();
});
