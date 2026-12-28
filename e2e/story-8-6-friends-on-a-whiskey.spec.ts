import { expect, test } from '@playwright/test';

import { demoFriends, logInWithFriends, userId } from './friends-support';
import { collectConsoleErrors, expectAccessible, expectNoSidewaysScroll, logInAsDemo, openBourbon } from './support';

test('story 8.6: friends who own or want a whiskey, below my own tastings', async ({ page }) => {
    const errors = collectConsoleErrors(page);
    await logInWithFriends(page);
    await openBourbon(page, 'Lantern Moth Barrel Proof');

    const friends = page.getByTestId('friend-on-bourbon');
    await expect(friends).toHaveCount(2);

    // Lee shares the wishlist only, Robin everything.
    const [lee, robin] = [friends.nth(0), friends.nth(1)];
    await expect(lee).toContainText('Lee Farrow');
    await expect(lee).toContainText('On their wishlist');
    await expect(lee).not.toContainText('stars');
    for (const text of ['Robin Ashdown', 'robin_pours', 'Owns it', '5 of 5 stars', 'Warm caramel', 'Long and dry.'])
        await expect(robin).toContainText(text);
    await expect(robin.getByRole('term')).toHaveText(['Nose', 'Finish']);
    await expect(robin.getByRole('link')).toHaveAttribute('href', `/friends/${userId(demoFriends.robin)}`);

    const top = async (testId: string) => (await page.getByTestId(testId).boundingBox())!.y;
    expect(await top('friends-on-bourbon')).toBeGreaterThan(await top('my-tastings'));

    for (const colorScheme of ['light', 'dark'] as const) {
        await page.emulateMedia({ colorScheme });
        await expectAccessible(page, errors);
    }
    await page.setViewportSize({ width: 320, height: 640 });
    await expectNoSidewaysScroll(page);
});

test('story 8.6: finished looks like tasted, and nothing extra without friends', async ({ page, browser }) => {
    await logInWithFriends(page);
    // Robin finished the only bottle: to friends it's just Tasted.
    await openBourbon(page, 'Paper Heron');
    await expect(page.getByTestId('friend-on-bourbon')).toContainText('Tasted it');
    await expect(page.getByTestId('friends-on-bourbon')).not.toContainText(/finished/i);

    const context = await browser.newContext();
    const alone = await context.newPage();
    await logInAsDemo(alone);
    await openBourbon(alone, 'Lantern Moth Barrel Proof');
    await expect(alone.getByTestId('my-tastings')).toBeVisible();
    await expect(alone.getByTestId('friends-on-bourbon')).toHaveCount(0);
    await context.close();
});
