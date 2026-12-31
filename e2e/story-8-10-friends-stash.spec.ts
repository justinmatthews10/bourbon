import { expect, test, type Page } from '@playwright/test';

import { SOME, shelve } from './friend-shelves';
import { anotherPhone, befriend, signUpWithUsername, sql, userId } from './friends-support';
import { collectConsoleErrors, expectAccessible, expectNoSidewaysScroll } from './support';

const PHONE = { width: 390, height: 844 };
const DESKTOP = { width: 1280, height: 844 };

const chip = (page: Page, name: 'want' | 'new' | 'both') => page.getByTestId(`chip-${name}`);
const slot = (page: Page, name: string) => page.getByRole('button', { name: new RegExp(`^${name},`) });
const slots = (page: Page) => page.getByTestId('slot');
const rows = (page: Page) => page.getByTestId('shelf-row');
const view = (page: Page, name: 'Grid' | 'List') => page.getByRole('button', { name, exact: true });
const sheet = (page: Page) => page.getByTestId('details-sheet');
const docked = (page: Page) => page.getByTestId('details');

/** Someone new on `page` with a friend Robin. Of `SOME`, Robin owns all but the last 2 and tasted those. */
async function withRobin(page: Page) {
    const me = await signUpWithUsername(page);
    const other = await anotherPhone(page.context().browser()!);
    const robin = await signUpWithUsername(other);
    await other.context().close();
    sql("update users set name = 'Robin Ashdown', shares_notes = true where email = :'email'", { email: robin.email });
    befriend(robin.email, me.email);
    shelve(robin.email, 'owned', [...SOME.slice(0, 10), [SOME[10], 4.5], SOME[11]]);
    shelve(robin.email, 'tasted', [[SOME[12], 3], SOME[13]]);
    sql("update tastings set palate = 'Huge oak, then caramel.' where user_id = :'id' and stars = 4.5", {
        id: userId(robin.email),
    });
    // I want 2 of what they own, own 1 myself, and tasted another.
    shelve(me.email, 'wishlist', SOME.slice(0, 2));
    shelve(me.email, 'owned', [[SOME[2], 3.5]]);
    shelve(me.email, 'tasted', [SOME[3]]);

    return { me, robin, path: `/friends/${userId(robin.email)}` };
}

/** From the top of the page to the first bottle. */
async function firstBottle(page: Page, path: string, view: 'grid' | 'list') {
    await page.goto('/catalog');
    await page.evaluate((view) => window.localStorage.setItem('stash-view', view), view);
    await page.goto(path);
    const first = (view === 'grid' ? slots(page) : rows(page)).first();
    await expect(first).toBeVisible();
    expect(await page.evaluate(() => window.scrollY)).toBe(0);

    return (await first.boundingBox())!.y;
}

test('story 8.10: the first bottle starts at most 30px lower than on my own stash', async ({ page }) => {
    await page.setViewportSize(PHONE);
    const { path } = await withRobin(page);
    for (const view of ['grid', 'list'] as const) {
        const [mine, theirs] = [await firstBottle(page, '/shelf', view), await firstBottle(page, path, view)];
        expect(theirs - mine, `${view}: mine at ${mine}, theirs at ${theirs}`).toBeLessThanOrEqual(30);
    }
});

test('story 8.10: marks and chips say what a friend’s bottles are to me', async ({ page }) => {
    await page.setViewportSize(PHONE);
    const { path } = await withRobin(page);
    await page.goto(path);
    await expect(page.getByRole('heading', { level: 1 })).toHaveText('Robin Ashdown');
    await expect(page.getByTestId('friend-line')).toHaveText(/^@t_\w+ · 12 owned · 2 tasted$/);
    await expect(page.getByRole('navigation', { name: 'Robin Ashdown' }).getByRole('link')).toHaveText([
        'Stash',
        'Stats',
        'You and Robin',
    ]);

    await view(page, 'Grid').click();
    await expect(slots(page)).toHaveCount(12);
    await expect(page.getByTestId('mark-want')).toHaveCount(2);
    await expect(page.getByTestId('mark-own')).toHaveCount(1);
    await expect(slot(page, SOME[1])).toHaveAccessibleName(`${SOME[1]}, Uncommon, Owned · 1 sealed, On your wishlist`);
    await expect(slot(page, SOME[2])).toHaveAccessibleName(`${SOME[2]}, Rare, Owned · 1 sealed, You own it`);
    await expect(slot(page, SOME[3])).toHaveAccessibleName(`${SOME[3]}, Epic, Owned · 1 sealed`);
    await expect(page.getByTestId('mark-legend')).toHaveText('On your wishlistYou own it');

    await expect(chip(page, 'want')).toHaveText('You want 2');
    await expect(chip(page, 'new')).toHaveText('New to you 8');
    await expect(chip(page, 'both')).toHaveText('Both own 1');
    for (const [name, left] of [
        ['want', 2],
        ['new', 8],
        ['both', 1],
    ] as const) {
        await chip(page, name).click();
        await expect(slots(page)).toHaveCount(left);
        await expect(chip(page, name)).toHaveAttribute('aria-pressed', 'true');
        await expect(page.locator('[data-testid^=chip-][aria-pressed=true]')).toHaveCount(1);
        await expect(page).toHaveURL(new RegExp(`\\?compare=${name}$`));
    }
    await expect(page.getByTestId('match-count')).toHaveText('1 whiskey matches: Both own');

    // It's in the address, and the other tab has only the one that can apply.
    await page.reload();
    await expect(slots(page)).toHaveCount(1);
    await chip(page, 'both').click();
    await expect(slots(page)).toHaveCount(12);
    await expect(page).toHaveURL(new RegExp(`${path}$`));
    const tabs = page.getByRole('navigation', { name: 'Robin’s shelf' });
    await tabs.getByRole('link', { name: /^Tasted/ }).click();
    await expect(slots(page)).toHaveCount(2);
    await expect(page.locator('[data-testid^=chip-]')).toHaveText(['New to you 2']);
    await tabs.getByRole('link', { name: /^Wishlist/ }).click();
    await expect(page.getByTestId('shelf-empty')).toBeVisible();
    await expect(page.locator('[data-testid^=chip-]')).toHaveCount(0);

    // The numbers follow the search, and a chip counts there too.
    await page.goto(path);
    await page.getByRole('searchbox', { name: 'Search Robin’s shelf' }).fill('paper heron');
    await expect(chip(page, 'new')).toHaveText('New to you 0');
    await expect(chip(page, 'want')).toHaveText('You want 2');
    await chip(page, 'want').click();
    await expect(page.getByTestId('shelf-result')).toHaveCount(2);
    await expect(page.getByTestId('shelf-result').first()).toContainText('On your wishlist');
});

test('story 8.10: adding to my wishlist from the details keeps the place and the details', async ({ page }) => {
    await page.setViewportSize(PHONE);
    const { me, path } = await withRobin(page);
    const wanted = SOME[10];
    await page.goto(`${path}?compare=new`);
    await view(page, 'Grid').click();
    await expect(chip(page, 'new')).toHaveText('New to you 8');
    await slot(page, wanted).click();
    await expect(sheet(page).getByTestId('details-shelf')).toHaveText('Robin: 1 sealed');
    await expect(sheet(page)).toContainText('4.5 of 5 stars');
    await expect(sheet(page).getByTestId('friend-note')).toHaveText('Palate: “Huge oak, then caramel.”');
    await expect(sheet(page).getByTestId('your-side')).toHaveText('You: not on your shelf yet');

    await sheet(page).getByTestId('add-to-wishlist').click();
    // It left the list, because it isn't new to me now. The details stay, and say so.
    const line = sheet(page).getByText('You: on your wishlist');
    await expect(line).toBeFocused();
    await expect(sheet(page).getByRole('heading')).toHaveText(wanted);
    await expect(sheet(page).getByTestId('friend-note')).toBeVisible();
    await expect(sheet(page).getByTestId('add-to-wishlist')).toHaveCount(0);
    await expect(page).toHaveURL(new RegExp(`${path}\\?compare=new$`));
    await expect(chip(page, 'new')).toHaveText('New to you 7');
    await expect(chip(page, 'want')).toHaveText('You want 3');
    await sheet(page).getByRole('button', { name: 'Close' }).click();
    await expect(sheet(page)).toHaveCount(0);
    await expect(slot(page, wanted)).toHaveCount(0);
    await expect(page.getByRole('button', { name: 'Filters' })).toBeFocused();
    expect(
        sql("select count(*) from shelf_entries where user_id = :'id' and state = 'wishlist'", {
            id: userId(me.email),
        }),
    ).toBe('3');
});

test('story 8.10: the last one a chip leaves can be added, with its details still there', async ({ page }) => {
    const { me, path } = await withRobin(page);
    shelve(me.email, 'tasted', SOME.slice(4, 11));
    await page.goto(`${path}?compare=new`);
    await view(page, 'Grid').click();
    await expect(slots(page)).toHaveCount(1);
    await slot(page, SOME[11]).click();
    const wide = page.viewportSize()!.width >= 1024;
    const details = wide ? docked(page) : sheet(page);
    await details.getByTestId('add-to-wishlist').click();
    await expect(details.getByTestId('your-side')).toHaveText('You: on your wishlist');
    await expect(details.getByRole('heading')).toHaveText(SOME[11]);
    await expect(slots(page)).toHaveCount(0);
    if (wide) await expect(page.getByTestId('status')).toHaveText(`${SOME[11]} is on your wishlist.`);
});

let cleanUp = (): unknown => undefined;
test.afterEach(() => cleanUp());

test('story 8.10: the details beside a friend’s bottles stay through a new order, chip and page', async ({ page }) => {
    await page.setViewportSize(DESKTOP);
    const { robin, path } = await withRobin(page);
    // More than one page of them.
    sql(
        `with made as (
            insert into products (name, brand, distillery_name, styles, proof, availability, status, created_at, updated_at)
            select 'Zpage ' || :'tag' || ' ' || number, 'Zpage', 'Made-Up Hollow', '["bourbon"]', 90, 'wide', 'approved', now(), now()
            from generate_series(1, 35) number returning id
        ), kept as (
            insert into shelf_entries (user_id, product_id, state, created_at, updated_at)
            select :'id', id, 'owned', now() - interval '1 day', now() from made returning product_id
        )
        insert into bottles (user_id, product_id, status, created_at, updated_at)
        select :'id', product_id, 'sealed', now() - interval '1 day', now() from kept`,
        { id: userId(robin.email), tag: robin.username },
    );
    // Gone afterwards, so the catalog stays as small as other tests expect.
    cleanUp = () =>
        sql(
            `delete from bottles where user_id = :'id';
            delete from shelf_entries where user_id = :'id';
            delete from products where name like 'Zpage ' || :'tag' || ' %'`,
            { id: userId(robin.email), tag: robin.username },
        );
    await page.goto(path);
    await view(page, 'Grid').click();
    await slot(page, SOME[10]).click();
    const expectKept = async () => {
        await expect(docked(page).getByRole('heading')).toHaveText(SOME[10]);
        await expect(docked(page).getByTestId('add-to-wishlist')).toBeVisible();
        await expect(docked(page).getByTestId('friend-note')).toBeVisible();
    };
    await expectKept();
    await page.getByLabel('Sort', { exact: true }).selectOption({ label: 'Rarity' });
    await expect(slots(page).first()).toHaveAccessibleName(/Legendary/);
    await expectKept();
    await chip(page, 'both').click();
    await expect(slots(page)).toHaveCount(1);
    await expectKept();
    await chip(page, 'both').click();
    await expect(slots(page)).toHaveCount(40);
    await page.getByRole('link', { name: 'Next' }).click();
    await expect(page).toHaveURL(/page=2$/);
    await expect(slots(page)).toHaveCount(7);
    await expectKept();

    // What they stop sharing goes, from the details too.
    sql("update users set shares_notes = false where email = :'email'", { email: robin.email });
    await page.getByRole('link', { name: 'Previous' }).click();
    await expect(slots(page)).toHaveCount(40);
    await expect(docked(page).getByRole('heading')).toHaveText(SOME[10]);
    await expect(docked(page).getByTestId('friend-note')).toHaveCount(0);
    sql("update users set shares_stash = false where email = :'email'", { email: robin.email });
    await chip(page, 'new').click();
    await expect(page.getByTestId('kept-private')).toHaveText('Robin keeps their stash private.');
    await expect(page.getByRole('main')).not.toContainText(SOME[10]);
});

test('story 8.10: the list shows both ratings and what I have', async ({ page }) => {
    const { me, path } = await withRobin(page);
    shelve(me.email, 'tasted', [[SOME[10], 2]]);
    await page.goto(path);
    const row = (name: string) => rows(page).filter({ has: page.getByRole('link', { name, exact: true }) });
    await expect(row(SOME[10]).getByTestId('my-rating')).toHaveText('Robin 4.5 of 5 stars');
    await expect(row(SOME[10]).getByTestId('your-rating')).toHaveText('You 2 of 5 stars');
    await expect(row(SOME[10]).getByTestId('your-side')).toHaveCount(0);
    await expect(row(SOME[2]).getByTestId('my-rating')).toHaveCount(0);
    await expect(row(SOME[2]).getByTestId('your-rating')).toHaveText('You 3.5 of 5 stars');
    await expect(row(SOME[2]).getByTestId('your-side')).toHaveText('You own it');
    await expect(row(SOME[0]).getByTestId('your-side')).toHaveText('On your wishlist');
    await expect(row(SOME[3]).getByTestId('your-side')).toHaveText('You tasted it');
    await expect(row(SOME[5]).getByTestId('your-side')).toHaveCount(0);
});

test('story 8.10: chips and details work with the keyboard', async ({ page, browserName }) => {
    // Safari reaches buttons with Option and Tab.
    const tab = browserName === 'webkit' ? 'Alt+Tab' : 'Tab';
    await page.setViewportSize(PHONE);
    const { path } = await withRobin(page);
    await page.goto(path);
    await view(page, 'Grid').click();
    await chip(page, 'want').focus();
    await page.keyboard.press('Enter');
    await expect(slots(page)).toHaveCount(2);
    await expect(chip(page, 'want')).toBeFocused();
    await page.keyboard.press(tab);
    await expect(chip(page, 'new')).toBeFocused();
    await page.keyboard.press('Space');
    await expect(slots(page)).toHaveCount(8);
    await slots(page).first().focus();
    await page.keyboard.press('Enter');
    await expect(sheet(page)).toBeVisible();
    await page.keyboard.press('Escape');
    await expect(sheet(page)).toHaveCount(0);
    await expect(slots(page).first()).toBeFocused();
});

for (const colorScheme of ['light', 'dark'] as const) {
    test(`story 8.10: accessible in ${colorScheme}, and fits every screen`, async ({ page }) => {
        test.slow();
        const errors = collectConsoleErrors(page);
        await page.emulateMedia({ colorScheme });
        const { path } = await withRobin(page);
        for (const size of [{ width: 320, height: 640 }, PHONE, DESKTOP]) {
            await page.setViewportSize(size);
            await page.goto(`${path}?compare=new`);
            await view(page, 'List').click();
            await expectNoSidewaysScroll(page);
            await expectAccessible(page, errors);
            await view(page, 'Grid').click();
            await expectNoSidewaysScroll(page);
            for (const button of await page.locator('[data-testid^=chip-]').all()) {
                expect((await button.boundingBox())!.height).toBeGreaterThanOrEqual(44);
            }
            await slot(page, SOME[10]).click();
            const details = size === DESKTOP ? docked(page) : sheet(page);
            await expect(details.getByTestId('add-to-wishlist')).toBeVisible();
            await expectNoSidewaysScroll(page);
            await expectAccessible(page, errors);
            await page.goto('about:blank');
        }
    });
}
