import { expect, test, type Page } from '@playwright/test';

import {
    anotherPhone,
    befriend,
    demoFriends,
    logInWithFriends,
    signUpWithUsername,
    sql,
    userId,
} from './friends-support';
import {
    addBottles,
    collectConsoleErrors,
    expectAccessible,
    expectNoSidewaysScroll,
    openBourbon,
    rate,
} from './support';

const lines = (page: Page) => page.getByTestId('feed-line');
const place = (page: Page) => page.getByRole('navigation', { name: 'Main' }).getByRole('link', { name: /^Friends/ });

/** The dot on Friends, and what a screen reader says with it. */
async function expectNews(page: Page, news: boolean) {
    await expect(place(page)).toHaveAccessibleName(news ? 'Friends, something new' : 'Friends');
    await expect(place(page).getByTestId('friends-dot')).toHaveCount(news ? 1 : 0);
}

test('story 8.5: what a friend does shows in the feed, with a dot until it is opened', async ({ page, browser }) => {
    const errors = collectConsoleErrors(page);
    const me = await signUpWithUsername(page);
    const other = await anotherPhone(browser);
    const friend = await signUpWithUsername(other);
    befriend(friend.email, me.email);
    await page.goto('/friends/news');
    await expect(page.getByTestId('feed')).toContainText('Nothing new from your friends.');
    await expectNews(page, false);

    await openBourbon(other, 'Lantern Moth Barrel Proof');
    await addBottles(other, 3);
    await rate(other, 3.5, '2026-01-02');
    await openBourbon(other, 'Paper Heron');
    await addBottles(other);
    await openBourbon(other, 'Crooked Ladder Top Rung');
    await rate(other, 2.5, '2026-01-03');

    await page.goto('/catalog');
    await expectNews(page, true);
    await place(page).click();
    await expect(page.getByRole('heading', { level: 1, name: 'Friends' })).toBeVisible();
    await expectNews(page, false);
    await page.goto('/friends/news');
    await expect(lines(page)).toHaveCount(2);
    await expectNews(page, false);
    const added = lines(page).filter({ hasText: 'added 2 whiskeys' });
    const rated = lines(page).filter({ hasText: 'rated' });
    await expect(rated.getByRole('link', { name: 'Crooked Ladder Top Rung' })).toBeVisible();
    await expect(rated).toContainText('2.5 of 5 stars');
    await expect(rated).toContainText('Tasted Jan 3, 2026');
    const id = userId(friend.email);
    await expect(rated.getByRole('link', { name: friend.name })).toHaveAttribute('href', `/friends/${id}`);

    // The day's whiskeys are one line that opens, by keyboard too.
    const whiskey = added.getByRole('link', { name: 'Paper Heron' });
    await expect(whiskey).toBeHidden();
    await added.locator('summary', { hasText: 'Show the 2 whiskeys' }).focus();
    await page.keyboard.press('Enter');
    await expect(whiskey).toBeVisible();
    const both = added.getByRole('listitem').filter({ hasText: 'Lantern Moth Barrel Proof' });
    await expect(both).toContainText('3.5 of 5 stars');
    await expect(both).toContainText('Tasted Jan 2, 2026');
    for (const colorScheme of ['light', 'dark'] as const) {
        await page.emulateMedia({ colorScheme });
        await expectAccessible(page, errors);
    }
    await page.setViewportSize({ width: 320, height: 640 });
    await expectNoSidewaysScroll(page);
    await whiskey.click();
    await expect(page.getByRole('heading', { level: 1, name: 'Paper Heron' })).toBeVisible();
    await other.context().close();
});

test('story 8.5: older news is on the next page', async ({ page, browser }) => {
    const me = await signUpWithUsername(page);
    const other = await anotherPhone(browser);
    const friend = await signUpWithUsername(other);
    befriend(friend.email, me.email);
    await openBourbon(other, 'Paper Heron');
    await addBottles(other);
    sql(
        `update bottles set created_at = now() - interval '31 days' where user_id = :'id';
        insert into tastings (user_id, product_id, tasted_on, stars, created_at, updated_at)
        select user_id, product_id, current_date, 4, now() - n * interval '1 day', now()
        from shelf_entries, generate_series(1, 30) as n where user_id = :'id'`,
        { id: userId(friend.email) },
    );

    await page.goto('/friends/news');
    await expect(lines(page)).toHaveCount(30);
    await page.getByRole('link', { name: 'Older', exact: true }).click();
    await expect(page.getByText('Page 2 of 2')).toBeVisible();
    await expect(lines(page)).toHaveCount(1);
    await expect(lines(page)).toContainText(' added');
    await expect(lines(page).getByRole('link', { name: 'Paper Heron' })).toBeVisible();
    await page.getByRole('link', { name: 'Newer', exact: true }).click();
    await expect(lines(page)).toHaveCount(30);
    await other.context().close();
});

test('story 8.5: the wishlist, and something found on it', async ({ page }) => {
    await logInWithFriends(page);
    await page.goto('/friends/news');
    const kim = lines(page).filter({ has: page.locator(`a[href="/friends/${userId(demoFriends.kim)}"]`) });
    await expect(
        kim.filter({ hasText: 'Kim found' }).getByRole('link', { name: 'Sleepy Anvil Night Shift' }),
    ).toBeVisible();
    const robin = lines(page).filter({ has: page.locator(`a[href="/friends/${userId(demoFriends.robin)}"]`) });
    await expect(
        robin.filter({ hasText: 'Robin is looking for' }).getByRole('link', { name: 'Crooked Ladder Top Rung' }),
    ).toBeVisible();
    // Only the wishlist is shared, so not the bottle.
    const lee = lines(page).filter({ has: page.locator(`a[href="/friends/${userId(demoFriends.lee)}"]`) });
    await expect(lee).toHaveCount(1);
    await expect(lee).toContainText('Lee is looking for');
    await expect(lee.getByRole('link', { name: 'Lantern Moth Barrel Proof' })).toBeVisible();
});
