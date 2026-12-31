import { expect, test, type Page } from '@playwright/test';

import { putOnShelf, withRobin } from './friend-shelves';
import { sql } from './friends-support';

const WHISKEY = 'Paper Heron Small Batch';

async function robinOwnsOne(page: Page) {
    const people = await withRobin(page);
    putOnShelf(people.robin, { [WHISKEY]: { state: 'owned', stars: 4 } });

    return people;
}

const removeMe = (one: string, other: string) =>
    sql(
        `delete from friendships using users one, users other where one.email = :'one' and other.email = :'other'
        and low_user_id = least(one.id, other.id) and high_user_id = greatest(one.id, other.id)`,
        { one, other },
    );

async function openDetails(page: Page, address: string) {
    await page.goto(address);
    await page.getByRole('button', { name: 'Grid', exact: true }).click();
    await page.getByRole('button', { name: new RegExp(`^${WHISKEY},`) }).click();
}

/** As after every other tap on the page of a former friend (story-8-3-regression-former-friend). */
async function expectLeft(page: Page) {
    await expect(page.getByTestId('request-problem').filter({ hasText: /./ })).toHaveCount(0);
    await expect(page).toHaveURL(/\/friends$/);
    await expect(page.locator('body')).not.toContainText('Robin Ashdown');
}

test('story 8.10 regression: adding from the details of someone who removed me leaves their page', async ({ page }) => {
    const { me, robin, address } = await robinOwnsOne(page);
    await openDetails(page, address);
    removeMe(me, robin);
    await page.getByTestId('add-to-wishlist').click();
    await expectLeft(page);
});

test('story 8.11 regression: adding from "You and Robin" of someone who removed me leaves their page', async ({
    page,
}) => {
    const { me, robin, address } = await robinOwnsOne(page);
    await page.goto(`${address}/together`);
    removeMe(me, robin);
    await page.getByTestId('add-to-wishlist').click();
    await expectLeft(page);
});

test('story 8.10 regression: a server error while adding shows in the open details', async ({ page }) => {
    await page.setViewportSize({ width: 375, height: 812 });
    const { address } = await robinOwnsOne(page);
    await openDetails(page, address);
    await page.route('**/catalog/*/shelf', (route) => route.fulfill({ status: 500, body: '' }));
    await page.getByTestId('add-to-wishlist').click();
    await expect(page.getByText('Something went wrong on our side.').first()).toBeAttached();
    const sheet = page.getByTestId('details-sheet');
    await expect(sheet).toContainText('Something went wrong on our side.');
    // The message isn't on top of it.
    await sheet.getByRole('button', { name: 'Close', exact: true }).click();
    await expect(sheet).toHaveCount(0);
});

test('story 8.3 regression: a server error while removing a friend shows in the question', async ({ page }) => {
    const { address } = await robinOwnsOne(page);
    await page.goto(`${address}/stats`);
    await page.getByRole('button', { name: 'More about Robin Ashdown' }).click();
    await page
        .getByRole('dialog')
        .getByRole('button', { name: /^Remove friend/ })
        .click();
    await page.route('**/friends/*', (route) => route.fulfill({ status: 500, body: '' }));
    await page.getByTestId('confirm').click();
    await expect(page.getByText('Something went wrong on our side.').first()).toBeAttached();
    await expect(page.getByRole('alertdialog')).toContainText('Something went wrong on our side.');
});

test('story 8.11 regression: "You and ..." fits 320px with a long name', async ({ page }) => {
    const { robin, address } = await robinOwnsOne(page);
    sql("update users set name = 'christopher.montgomery@example.com' where email = :'robin'", { robin });
    await page.setViewportSize({ width: 320, height: 640 });
    await page.goto(`${address}/together`);
    await expect(page.getByRole('heading', { level: 2 }).first()).toBeVisible();
    expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(320);
});

test('story 8.11 regression: focus stays on the button when adding fails', async ({ page }) => {
    const { address } = await robinOwnsOne(page);
    await page.goto(`${address}/together`);
    await page.route('**/catalog/*/shelf', (route) => route.fulfill({ status: 500, body: '' }));
    await page.getByTestId('add-to-wishlist').focus();
    await page.keyboard.press('Enter');
    await expect(page.getByTestId('request-problem')).toContainText('Something went wrong');
    await expect(page.locator('body')).not.toBeFocused();
});
