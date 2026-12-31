import { expect, test, type Page } from '@playwright/test';

import { another, befriend, logInWithFriends, signUpWithUsername, sql } from './friends-support';
import { collectConsoleErrors, expectAccessible, expectNoSidewaysScroll } from './support';

const PHONE = { width: 390, height: 844 };

/** Someone who asked, and waits. */
const ask = (asker: string, asked: string) =>
    sql(
        `insert into friendships (low_user_id, high_user_id, asked_by, state, created_at, updated_at)
        select least(one.id, other.id), greatest(one.id, other.id), one.id, 'waiting', now(), now()
        from users one, users other where one.email = :'asker' and other.email = :'asked'`,
        { asker, asked },
    );

/** Someone who isn't logged in anywhere. Faster than signing them up, because they only have to be there. */
function person(name: string, shares = { stash: true, wishlist: true }) {
    const email = `card-${crypto.randomUUID()}@example.test`;
    sql(
        `insert into users (name, email, date_of_birth, shares_stash, shares_wishlist, created_at, updated_at)
        values (:'name', :'email', '1980-01-15', :'stash', :'wishlist', now(), now())`,
        { name, email, stash: String(shares.stash), wishlist: String(shares.wishlist) },
    );

    return email;
}

/** The first `count` whiskeys of the catalog by name, on someone's shelf. */
const fill = (email: string, state: 'owned' | 'wishlist', count: number, after = 0) =>
    sql(
        `insert into shelf_entries (user_id, product_id, state, created_at, updated_at)
        select users.id, picked.id, :'state', now(), now()
        from users, (select id from products where status = 'approved' order by name limit :count offset :after) picked
        where email = :'email'`,
        { email, state, count: String(count), after: String(after) },
    );

/** One for everything they own, all added today, so it's in the news. */
const bottles = (email: string) =>
    sql(
        `insert into bottles (user_id, product_id, created_at, updated_at)
        select user_id, product_id, now(), now() from shelf_entries join users on users.id = user_id
        where email = :'email' and state = 'owned'`,
        { email },
    );

const cards = (page: Page) => page.getByTestId('friend');

test('story 8.7: the first friend is on the screen, with a request waiting and a full feed', async ({ page }) => {
    const me = await signUpWithUsername(page);
    for (const name of ['Robin Ashdown', 'Kim Larkspur', 'Sam Whitlock']) {
        const email = person(name);
        fill(email, 'owned', 14);
        fill(email, 'wishlist', 3, 14);
        bottles(email);
        befriend(email, me.email);
    }
    ask(person('Priya Marsh'), me.email);
    await page.setViewportSize(PHONE);
    await page.goto('/friends');
    await expect(page.getByTestId('request')).toBeVisible();
    await expect(cards(page)).toHaveCount(3);
    // Each of the three did two things today, and only the first few of those are here.
    await expect(page.getByTestId('latest').getByTestId('feed-line')).toHaveCount(3);

    const first = (await cards(page).first().boundingBox())!;
    const bar = page.getByTestId('tab-bar').filter({ visible: true });
    const end = (await bar.count()) ? (await bar.boundingBox())!.y : PHONE.height;
    expect(await page.evaluate(() => window.scrollY)).toBe(0);
    expect(first.y + first.height).toBeLessThanOrEqual(end);

    // However much news there is, it's below all of them, so it can't push a card down.
    const last = (await cards(page).last().boundingBox())!;
    const news = (await page.getByTestId('latest').boundingBox())!;
    expect(news.y).toBeGreaterThanOrEqual(last.y + last.height);
});

test('story 8.7: a card shows the newest bottles, my marks and what there is to find, and opens their page', async ({
    page,
}) => {
    const errors = collectConsoleErrors(page);
    const me = await signUpWithUsername(page);
    const robin = person('Robin Ashdown');
    fill(robin, 'owned', 6);
    fill(me.email, 'wishlist', 1);
    fill(me.email, 'owned', 1, 1);
    const kim = person('Kim Larkspur', { stash: true, wishlist: false });
    fill(kim, 'owned', 3, 1);
    const lee = person('Lee Farrow', { stash: false, wishlist: true });
    fill(lee, 'wishlist', 2);
    const quiet = person('Quinn Quiet', { stash: false, wishlist: false });
    fill(quiet, 'owned', 2);
    for (const email of [robin, kim, lee, quiet]) befriend(email, me.email);
    await page.goto('/friends');

    const card = (name: string) => cards(page).filter({ has: page.getByRole('link', { name, exact: true }) });
    const slots = (name: string) => card(name).getByTestId('marked-slot');
    await expect(card('Robin Ashdown').getByTestId('friend-hint')).toHaveText('6 owned1 you want');
    await expect(slots('Robin Ashdown')).toHaveCount(4);
    await expect(card('Robin Ashdown').getByTestId('more-bottles')).toHaveText('+22 more');
    await expect(slots('Robin Ashdown').nth(0)).toHaveAccessibleName(/, On your wishlist$/);
    await expect(slots('Robin Ashdown').nth(1)).toHaveAccessibleName(/, You own it$/);
    await expect(card('Kim Larkspur').getByTestId('friend-hint')).toHaveText('3 owned · 2 new to you');
    await expect(card('Kim Larkspur').getByTestId('more-bottles')).toHaveCount(0);
    await expect(card('Lee Farrow').getByTestId('friend-hint')).toHaveText('Shares a wishlist only');
    await expect(slots('Lee Farrow')).toHaveCount(2);
    await expect(card('Quinn Quiet')).toHaveText('Quinn Quiet');
    await expect(slots('Quinn Quiet')).toHaveCount(0);

    for (const colorScheme of ['light', 'dark'] as const) {
        await page.emulateMedia({ colorScheme });
        await expectAccessible(page, errors);
    }
    const before = page.viewportSize()!;
    await page.setViewportSize({ width: 320, height: 640 });
    await expectNoSidewaysScroll(page);
    await page.setViewportSize(before);

    // A tap on a bottle counts as one on the card.
    const slot = (await slots('Robin Ashdown').nth(2).boundingBox())!;
    await page.mouse.click(slot.x + slot.width / 2, slot.y + slot.height / 2);
    await expect(page.getByRole('heading', { level: 1, name: 'Robin Ashdown' })).toBeVisible();
    // Back asks for the page again, and it starts afresh unless they did something on it. Only setting the focus isn't
    // something they did, and gets lost then. A key is.
    const askedAgain = page.waitForRequest((request) => new URL(request.url()).pathname === '/friends');
    await page.goBack();
    await askedAgain;
    await page.keyboard.press('Tab');
    await cards(page).getByRole('link', { name: 'Kim Larkspur' }).focus();
    await page.keyboard.press('Enter');
    await expect(page.getByRole('heading', { level: 1, name: 'Kim Larkspur' })).toBeVisible();
});

test('story 8.7: Accept, Decline and the menu fit beside each other on a small phone', async ({ page, browser }) => {
    const errors = collectConsoleErrors(page);
    const me = await signUpWithUsername(page);
    const other = await another(browser);
    await other.page.context().close();
    ask(other.email, me.email);
    ask(person('Bartholomew Featherstonehaugh-Cholmondeley'), me.email);
    await page.setViewportSize({ width: 320, height: 640 });
    await page.goto('/friends');
    await expect(page.getByTestId('request')).toHaveCount(2);
    for (const request of await page.getByTestId('request').all()) {
        const boxes = await Promise.all(
            (await request.getByRole('button').all()).map((button) => button.boundingBox()),
        );
        expect(boxes).toHaveLength(3);
        for (const box of boxes) {
            expect(box!.y).toBe(boxes[0]!.y);
            expect(Math.min(box!.width, box!.height)).toBeGreaterThanOrEqual(44);
        }
    }
    await expectNoSidewaysScroll(page);
    await expectAccessible(page, errors);
    await expect(page.getByTestId('request').first()).toContainText('asked to be friends');
    // Someone without a username has only a name.
    await expect(page.getByTestId('request').first()).not.toContainText('@');
    await expect(page.getByTestId('request').last()).toContainText(`@${other.username}`);
});

test('story 8.7: See all opens the news, and the seeded friends are there', async ({ page }) => {
    await logInWithFriends(page);
    await page.goto('/friends');
    for (const name of ['Kim Larkspur', 'Lee Farrow', 'Robin Ashdown'])
        await expect(cards(page).getByRole('link', { name, exact: true })).toBeVisible();
    await page.getByRole('link', { name: 'See all news' }).click();
    await expect(page).toHaveURL('/friends/news');
});
