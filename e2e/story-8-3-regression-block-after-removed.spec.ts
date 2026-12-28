import { expect, test } from '@playwright/test';

import { another, befriend, signUpWithUsername, sql, userId } from './friends-support';

test('story 8.3 regression: blocking someone who removed me a moment earlier still blocks them', async ({
    page,
    browser,
}) => {
    const me = await signUpWithUsername(page);
    const other = await another(browser);
    befriend(me.email, other.email);
    for (const person of [page, other.page]) {
        await person.goto('/friends');
        await expect(person.getByTestId('friend')).toHaveCount(1);
    }
    await other.page.getByRole('button', { name: 'Remove Sam Taster' }).click();
    await other.page.getByTestId('confirm').click();
    await expect(other.page.getByTestId('status')).toHaveText('Sam Taster is off your friends list.');

    await page.getByRole('button', { name: 'Block Sam Taster' }).click();
    await page.getByTestId('confirm').click();
    await expect(page.getByTestId('status')).toContainText('Sam Taster is blocked.');
    await expect(page.getByTestId('blocked-person')).toContainText(other.username);
    expect(sql("select count(*) from blocks where user_id = :'id'", { id: userId(me.email) })).toBe('1');
});
