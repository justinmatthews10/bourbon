import { expect, test, type Page } from '@playwright/test';

import { putOnShelf, SOME } from './friend-shelves';
import { signUpWithUsername, sql, userId } from './friends-support';
import { collectConsoleErrors, expectAccessible, expectNoSidewaysScroll } from './support';

const PREVIEW = '/friends/preview';
const main = (page: Page) => page.getByRole('main');
const tabs = (page: Page) => page.getByRole('navigation', { name: 'Sam’s stash' });

async function withShelf(page: Page) {
    const me = await signUpWithUsername(page);
    putOnShelf(me.email, {
        [SOME[0]]: { state: 'owned', stars: 4 },
        [SOME[1]]: { state: 'owned' },
        [SOME[2]]: { state: 'tasted' },
        [SOME[3]]: { state: 'wishlist' },
    });
    sql("update tastings set nose = 'My private words' where user_id = :'id'", { id: userId(me.email) });

    return me;
}

const share = (email: string, stash: boolean, wishlist: boolean, notes: boolean) =>
    sql(
        `update users set shares_stash = :'stash', shares_wishlist = :'wishlist', shares_notes = :'notes'
        where email = :'email'`,
        { email, stash: String(stash), wishlist: String(wishlist), notes: String(notes) },
    );

/** Every way out leads to the preview itself, except back to the switches. And nothing on it changes anything. */
async function expectOnlyAPreview(page: Page) {
    const links = await main(page)
        .getByRole('link')
        .evaluateAll((all) => all.map((link) => new URL((link as HTMLAnchorElement).href).pathname));
    expect(links.filter((path) => path !== PREVIEW)).toEqual(['/friends/sharing']);
    const buttons = await main(page)
        .getByRole('button')
        .evaluateAll((all) => all.map((button) => button.ariaLabel ?? button.textContent ?? ''));
    for (const label of buttons) expect(label).toMatch(/^(Filters( \(\d\))?|Grid|List|Close)$|, Owned ·/);
    await expect(page.locator('[data-testid^=chip-], [data-testid^=mark-], [data-testid=your-side]')).toHaveCount(0);
    await expect(page.getByLabel('Sort', { exact: true })).toHaveCount(0);
}

test('story 8.9: the preview is my page as a friend sees it, and changes nothing', async ({ page }) => {
    const me = await withShelf(page);
    const changes: string[] = [];
    page.on('request', (request) => {
        if (request.method() !== 'GET') changes.push(request.url());
    });
    await page.goto(PREVIEW);
    await expect(page.getByTestId('preview-banner')).toContainText('This is your page as a friend sees it now.');
    await expect(page.getByTestId('preview-banner')).toContainText('They also see stats made from your stash.');
    await expect(page.getByRole('heading', { level: 1 })).toHaveText('Sam Taster');
    await expect(page.getByTestId('friend-line')).toHaveText(`@${me.username} · 2 owned · 1 tasted`);
    await expect(page.getByTestId('person-menu')).toHaveCount(0);
    await expect(page.getByRole('navigation', { name: 'Sam Taster' })).toHaveCount(0);
    await expect(page.getByTestId('shelf-row')).toHaveCount(2);
    await expect(page.getByTestId('my-rating')).toHaveText('Sam 4 of 5 stars');
    await expectOnlyAPreview(page);

    await page.getByRole('button', { name: 'Grid', exact: true }).click();
    await page.getByRole('button', { name: new RegExp(`^${SOME[0]},`) }).click();
    const details = page.getByTestId(page.viewportSize()!.width >= 1024 ? 'details' : 'details-sheet');
    await expect(details.getByTestId('details-shelf')).toHaveText('Sam: 1 sealed');
    await expect(details).not.toContainText('My private words');
    await expectOnlyAPreview(page);
    await page.keyboard.press('Escape');

    await tabs(page).getByRole('link', { name: 'Wishlist (1)' }).click();
    await expect(page).toHaveURL(/\/friends\/preview\?tab=wishlist$/);
    await expect(page.getByTestId('shelf-row')).toContainText(SOME[3]);
    await expectOnlyAPreview(page);
    await page.getByRole('searchbox', { name: 'Search Sam’s stash' }).fill('paper');
    await expect(page.getByTestId('shelf-result')).toHaveCount(4);
    await expectOnlyAPreview(page);
    await page.getByRole('button', { name: /^Filters/ }).click();
    await page.getByLabel('In their stash as').selectOption('tasted');
    await expect(page.getByTestId('shelf-result')).toHaveCount(1);
    await expect(page).toHaveURL(/\/friends\/preview\?tab=wishlist&q=paper&state=tasted$/);
    await page.getByRole('searchbox').fill('nothing like this');
    await expect(page.getByTestId('no-results')).toBeVisible();
    await expectOnlyAPreview(page);
    expect(changes).toEqual([]);

    await page.getByRole('link', { name: 'Back to What friends see' }).click();
    await expect(page).toHaveURL(/\/friends\/sharing$/);
});

test('story 8.9: the preview follows the switches of now', async ({ page }) => {
    const me = await withShelf(page);
    share(me.email, true, false, true);
    await page.goto(PREVIEW);
    await expect(page.getByTestId('kept-private')).toHaveText('Sam keeps their wishlist private.');
    await expect(tabs(page).getByRole('link')).toHaveText(['Owned (2)', 'Tasted (1)']);
    await page.getByRole('button', { name: 'Grid', exact: true }).click();
    await page.getByRole('button', { name: new RegExp(`^${SOME[0]},`) }).click();
    await expect(page.getByTestId('friend-note')).toHaveText('Nose: “My private words”');

    share(me.email, false, true, true);
    await page.goto(PREVIEW);
    await expect(page.getByTestId('preview-banner')).not.toContainText('stats');
    await expect(page.getByTestId('friend-line')).toHaveText(`@${me.username} · 1 on their wishlist`);
    await expect(page.getByTestId('shelf-row')).toHaveCount(1);
    await expectOnlyAPreview(page);

    share(me.email, false, false, true);
    await page.goto(PREVIEW);
    await expect(page.getByTestId('kept-private')).toHaveText('Sam keeps their stash and wishlist private.');
    await expect(page.getByRole('searchbox')).toHaveCount(0);
    for (const name of SOME.slice(0, 4)) await expect(main(page)).not.toContainText(name);
});

for (const colorScheme of ['light', 'dark'] as const) {
    test(`story 8.9: the preview is accessible in ${colorScheme}, and fits every screen`, async ({ page }) => {
        const errors = collectConsoleErrors(page);
        await page.emulateMedia({ colorScheme });
        await withShelf(page);
        for (const width of [320, 390, 1280]) {
            await page.setViewportSize({ width, height: 844 });
            for (const asked of ['', '?tab=wishlist', '?q=paper']) {
                await page.goto(PREVIEW + asked);
                await expect(page.getByTestId('preview-banner')).toBeVisible();
                await expectNoSidewaysScroll(page);
                await expectAccessible(page, errors);
            }
        }
    });
}
