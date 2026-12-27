import { expect, test, type Page } from '@playwright/test';

import { collectConsoleErrors, expectAccessible, expectNoSidewaysScroll, logIn, newAccount, signUp } from './support';

/** A new person on a seeded bourbon's page, so no other test has rated it for them. */
async function openAsNewPerson(page: Page, bourbon: string) {
    await signUp(page, newAccount());
    await expect(page.getByTestId('user-name')).toBeVisible();
    await page.goto(`/catalog?q=${encodeURIComponent(bourbon)}`);
    await page.getByTestId('result').first().click();
    await expect(page.getByRole('heading', { level: 1, name: bourbon })).toBeVisible();
}

const slider = (page: Page) => page.getByRole('slider', { name: 'Your rating' });

/** Taps the stars where this rating is: 3.5 is the left half of the fourth star. */
async function tapStars(page: Page, stars: number) {
    const box = (await page.getByTestId('stars').boundingBox())!;
    await page.getByTestId('stars').click({ position: { x: box.width * ((stars - 0.25) / 5), y: box.height / 2 } });
}

async function rate(page: Page, stars: number, day?: string) {
    await page.getByTestId('rate').click();
    await tapStars(page, stars);
    if (day) await page.getByLabel('Date tasted').fill(day);
    await page.getByTestId('tasting-submit').click();
    await expect(page.getByTestId('status')).toContainText('Rating saved.');
}

test('stories 3.1, 3.2 and 3.3: rate a bourbon, then see it in the history and in the search', async ({ page }) => {
    const errors = collectConsoleErrors(page);
    await page.setViewportSize({ width: 320, height: 700 });
    await openAsNewPerson(page, 'Lantern Moth Barrel Proof');
    const mine = page.getByTestId('my-tastings');
    await expect(mine).toContainText('No tastings yet.');
    await expectAccessible(page, errors);

    // Stars only, by touch.
    await page.getByTestId('rate').click();
    await tapStars(page, 3.5);
    await expect(page.getByTestId('stars-chosen')).toHaveText('3.5 of 5 stars');
    const today = await page.evaluate(() => {
        const now = new Date();
        return new Date(now.getTime() - now.getTimezoneOffset() * 60_000).toISOString().slice(0, 10);
    });
    await expect(page.getByLabel('Date tasted')).toHaveValue(today);
    await page.getByTestId('tasting-submit').click();
    await expect(page.getByTestId('status')).toHaveText('Rating saved. This bourbon is on your shelf as Tasted now.');
    await expect(page.getByTestId('tasting')).toHaveCount(1);

    // Everything filled in, on an earlier day.
    await page.getByTestId('rate').click();
    await tapStars(page, 5);
    await page.getByLabel('Date tasted').fill('2026-03-07');
    await page.getByLabel('Release (optional)').selectOption({ label: 'Batch A124' });
    await page.getByTestId('add-notes').click();
    await expect(page.getByRole('heading', { name: 'Notes and flavors' })).toBeFocused();
    await page.getByLabel('Nose').fill('Warm bread\nand apples');
    await page.getByLabel('Finish').fill('W'.repeat(80));
    await page.getByRole('group', { name: 'Sweet' }).getByLabel('Caramel').check();
    await page.getByRole('group', { name: 'Wood' }).getByLabel('Oak', { exact: true }).check();
    await expectNoSidewaysScroll(page);
    await expectAccessible(page, errors);
    await page.getByTestId('tasting-submit').click();
    await expect(page.getByTestId('status')).toHaveText('Rating saved.');

    const items = page.getByTestId('tasting');
    await expect(items).toHaveCount(2);
    await expect(items.nth(0)).toContainText('3.5 of 5 stars');
    await expect(items.nth(0).getByTestId('latest')).toBeVisible();
    await expect(items.nth(1).getByTestId('latest')).toHaveCount(0);
    await expect(items.nth(1)).toContainText('Mar 7, 2026 · Batch A124');
    await expect(items.nth(1)).toContainText('Warm bread');
    await expect(items.nth(1).getByRole('list', { name: 'Flavors' }).getByRole('listitem')).toHaveText([
        'Caramel',
        'Oak',
    ]);
    // (3.5 + 5) / 2 = 4.25
    await expect(page.getByTestId('average')).toHaveText('Your average: 4.3 of 5 stars, from 2 tastings');
    await expectNoSidewaysScroll(page);
    await expectAccessible(page, errors);

    await page.goto('/catalog?q=Lantern+Moth+Barrel+Proof');
    await expect(page.getByTestId('my-rating').first()).toHaveText('Your rating: 3.5 of 5 stars');
});

test('story 3.1: the stars work by keyboard, by sliding and with the two buttons', async ({ page }) => {
    await openAsNewPerson(page, 'Tin Rooster Full Crow');
    await page.getByTestId('rate').click();

    await page.getByTestId('tasting-submit').click();
    await expect(page.getByTestId('stars-error')).toHaveText('Choose from half a star to 5 stars.');
    await expect(slider(page)).toBeFocused();
    await expect(slider(page)).toHaveAttribute('aria-valuetext', 'Not rated yet');

    for (let press = 0; press < 7; press++) await page.keyboard.press('ArrowRight');
    await expect(slider(page)).toHaveAttribute('aria-valuetext', '3.5 of 5 stars');
    await page.keyboard.press('ArrowLeft');
    await expect(page.getByTestId('stars-chosen')).toHaveText('3 of 5 stars');

    await page.getByRole('button', { name: 'Half a star more' }).click();
    await expect(page.getByTestId('stars-chosen')).toHaveText('3.5 of 5 stars');
    await page.getByRole('button', { name: 'Half a star less' }).click();
    await page.getByRole('button', { name: 'Half a star less' }).click();
    await expect(page.getByTestId('stars-chosen')).toHaveText('2.5 of 5 stars');

    const box = (await page.getByTestId('stars').boundingBox())!;
    const y = box.y + box.height / 2;
    await page.mouse.move(box.x + 5, y);
    await page.mouse.down();
    await page.mouse.move(box.x + box.width * 0.5, y, { steps: 4 });
    // Past the end is still 5.
    await page.mouse.move(box.x + box.width + 30, y, { steps: 4 });
    await page.mouse.up();
    await expect(page.getByTestId('stars-chosen')).toHaveText('5 of 5 stars');

    await page.getByRole('button', { name: 'Cancel' }).click();
    await expect(page.getByRole('heading', { name: 'Your tastings' })).toBeFocused();
    await expect(page.getByTestId('my-tastings')).toContainText('No tastings yet.');
});

test('story 3.1: the same rating saved from two tabs at once is there once', async ({ page, context }) => {
    await openAsNewPerson(page, 'Paper Heron');
    const other = await context.newPage();
    await other.goto(page.url());
    for (const tab of [page, other]) {
        await tab.getByTestId('rate').click();
        await tapStars(tab, 4);
    }

    await Promise.all([page.getByTestId('tasting-submit').click(), other.getByTestId('tasting-submit').click()]);

    // Not the message: both tabs share one login, so either tab can get the other's.
    for (const tab of [page, other]) await expect(tab.getByTestId('tasting-form')).toHaveCount(0);
    await page.reload();
    await expect(page.getByTestId('tasting')).toHaveCount(1);
});

test('story 3.1: offline, the page says so and keeps the rating', async ({ page, context }) => {
    await openAsNewPerson(page, 'Paper Heron');
    await page.getByTestId('rate').click();
    await tapStars(page, 4);
    await context.setOffline(true);
    await page.getByTestId('tasting-submit').click();
    await expect(page.getByTestId('request-problem')).toHaveText(
        "Couldn't reach Bourbon. Check your connection and try again.",
    );
    await expect(page.getByTestId('stars-chosen')).toHaveText('4 of 5 stars');

    await context.setOffline(false);
    await page.getByTestId('tasting-submit').click();
    await expect(page.getByTestId('tasting')).toHaveCount(1);
});

test('story 3.4: change a tasting, and an old tab changes nothing', async ({ page, context }) => {
    const errors = collectConsoleErrors(page);
    await page.setViewportSize({ width: 320, height: 700 });
    await openAsNewPerson(page, 'Lantern Moth Barrel Proof');
    await rate(page, 2, '2026-02-01');

    await page.getByRole('link', { name: 'Edit the tasting from Feb 1, 2026' }).click();
    await expect(page.getByRole('heading', { level: 1 })).toHaveText('Change a tasting');
    await expect(page.getByTestId('stars-chosen')).toHaveText('2 of 5 stars');
    await expect(page.getByLabel('Date tasted')).toHaveValue('2026-02-01');
    await expectNoSidewaysScroll(page);
    await expectAccessible(page, errors);
    const old = await context.newPage();
    await old.goto(page.url());

    await tapStars(page, 4.5);
    await page.getByTestId('add-notes').click();
    await page.getByLabel('Palate').fill('Honey');
    await page.getByTestId('tasting-submit').click();
    await expect(page.getByTestId('status')).toHaveText('Tasting saved.');
    await expect(page.getByTestId('tasting')).toContainText('4.5 of 5 stars');
    await expect(page.getByTestId('tasting')).toContainText('Honey');

    await tapStars(old, 1);
    await old.getByTestId('tasting-submit').click();
    await expect(old.getByTestId('form-error')).toBeFocused();
    await expect(old.getByTestId('form-error')).toContainText('nothing was saved');
    await expect(old.getByTestId('stars-chosen')).toHaveText('1 of 5 stars');
    await page.reload();
    await expect(page.getByTestId('tasting')).toContainText('4.5 of 5 stars');
});

test('story 3.4: removing asks first, then the average uses what is left', async ({ page, context }) => {
    const errors = collectConsoleErrors(page);
    await page.setViewportSize({ width: 320, height: 700 });
    await openAsNewPerson(page, 'Paper Heron');
    await rate(page, 5, '2026-01-01');
    await rate(page, 2, '2026-02-01');
    await expect(page.getByTestId('average')).toContainText('3.5 of 5 stars');

    const remove = page.getByRole('button', { name: 'Remove the tasting from Feb 1, 2026' });
    const dialog = page.getByRole('alertdialog', { name: 'Remove this tasting?' });
    await remove.click();
    await expect(dialog).toContainText('Your rating of 2 of 5 stars from Feb 1, 2026 goes away');
    await expect(dialog.getByRole('button', { name: 'Keep it' })).toBeFocused();
    await expectNoSidewaysScroll(page);
    await expectAccessible(page, errors);
    await page.keyboard.press('Escape');
    await expect(dialog).toBeHidden();
    await expect(remove).toBeFocused();

    // Changed in another tab since: nothing goes, and the page says so instead of going back to the button.
    const other = await context.newPage();
    await other.goto(page.url());
    await other.getByRole('link', { name: 'Edit the tasting from Feb 1, 2026' }).click();
    await other.getByLabel('Date tasted').fill('2026-02-03');
    await other.getByTestId('tasting-submit').click();
    await expect(other.getByTestId('status')).toHaveText('Tasting saved.');
    await remove.click();
    await dialog.getByRole('button', { name: 'Remove' }).click();
    await expect(page.getByTestId('status')).toContainText("so it wasn't removed");
    await expect(page.getByTestId('status')).toBeFocused();
    await expect(page.getByTestId('tasting')).toHaveCount(2);

    await page.getByRole('button', { name: 'Remove the tasting from Feb 3, 2026' }).click();
    await context.setOffline(true);
    await dialog.getByRole('button', { name: 'Remove' }).click();
    await expect(dialog.getByTestId('request-problem')).toContainText("Couldn't reach Bourbon.");
    await context.setOffline(false);
    await dialog.getByRole('button', { name: 'Remove' }).click();
    await expect(page.getByTestId('status')).toHaveText('Tasting removed.');
    await expect(dialog).toBeHidden();
    await expect(page.getByTestId('tasting')).toHaveCount(1);
    await expect(page.getByTestId('average')).toHaveText('Your average: 5 of 5 stars, from 1 tasting');
});

test('story 3.1: a bourbon merged while someone rates it takes them to the kept one, with what they typed', async ({
    page,
    browser,
}) => {
    await openAsNewPerson(page, 'Paper Heron');
    const kept = page.url().split('/').pop()!;
    const name = `Paper Heron ${Date.now()}`;
    await page.goto('/suggestions/create');
    await page.getByLabel('Name', { exact: true }).fill(name);
    await page.getByLabel('Brand', { exact: true }).fill(name);
    await page.getByLabel('Distillery', { exact: true }).fill('Made-Up Hollow');
    await page.getByLabel('Proof', { exact: true }).fill('90');
    await page.getByTestId('suggestion-submit').click();
    await expect(page.getByRole('heading', { level: 1, name })).toBeVisible();
    const gone = page.url().split('/').pop()!;
    await page.getByTestId('rate').click();
    await tapStars(page, 4.5);
    await page.getByTestId('add-notes').click();
    await page.getByLabel('Nose').fill('Honey on toast');

    const admin = await browser.newPage();
    await logIn(admin, 'admin@example.test');
    // The other browsers run this at the same moment, and a merge is refused if the kept one changed meanwhile.
    await expect(async () => {
        await admin.goto(`/admin/catalog/${gone}/merge/${kept}`);
        await admin.getByTestId('merge').click();
        await expect(admin.getByTestId('status')).toContainText('is merged into', { timeout: 2000 });
    }).toPass();
    await admin.close();

    await page.getByTestId('tasting-submit').click();
    await expect(page.getByTestId('form-error')).toContainText("your rating wasn't saved");
    await expect(page.getByRole('heading', { level: 1 })).toHaveText('Paper Heron');
    await expect(page.getByTestId('stars-chosen')).toHaveText('4.5 of 5 stars');
    await expect(page.getByLabel('Nose')).toHaveValue('Honey on toast');

    await page.getByTestId('tasting-submit').click();
    await expect(page.getByTestId('tasting')).toContainText('Honey on toast');
});
