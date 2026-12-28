import { spawn } from 'node:child_process';
import { once } from 'node:events';
import { expect, test, type Browser, type Page } from '@playwright/test';

import { befriend, signUpWithUsername, sql } from './friends-support';
import { collectConsoleErrors, expectAccessible, expectNoSidewaysScroll } from './support';

/** Someone else, on their own phone. */
async function another(browser: Browser) {
    const page = await (await browser.newContext()).newPage();

    return { page, ...(await signUpWithUsername(page)) };
}

/** Keeps changes to this person waiting, so that everything sent meanwhile really happens at the same moment. */
async function holdUp(email: string) {
    const psql = spawn('psql', [process.env.E2E_DATABASE_URL!, '--no-psqlrc', '-qAt', '-v', `email=${email}`]);
    psql.stdin.write("begin; select pg_backend_pid() from users where email = :'email' for update;\n");
    const [pid] = (await once(psql.stdout, 'data')) as [Buffer];

    return {
        /** How many wait for this, in a row behind each other. */
        waiting: () =>
            Number(
                sql(
                    `with first as (select pid from pg_stat_activity where :pid = any(pg_blocking_pids(pid)))
                    select count(*) from pg_stat_activity
                    where pid in (select pid from first) or pg_blocking_pids(pid) && array(select pid from first)`,
                    { pid: pid.toString().trim() },
                ),
            ),
        release: async () => {
            psql.stdin.end('commit;\n');
            await once(psql, 'close');
        },
    };
}

const open = async (page: Page) => {
    await page.goto('/friends');
    await expect(page.getByRole('heading', { level: 1, name: 'Friends' })).toBeVisible();
};

const friend = (page: Page) => page.getByTestId('friend');
const status = (page: Page) => page.getByTestId('status');
const press = (page: Page, name: string) => page.getByRole('button', { name, exact: true }).click();
/** The button in the open question. */
const confirm = (page: Page) => page.getByTestId('confirm').click();

test('story 8.3: removing a friend asks first, and ends it on both sides', async ({ page, browser }) => {
    const errors = collectConsoleErrors(page);
    const me = await signUpWithUsername(page);
    const other = await another(browser);
    befriend(me.email, other.email);
    await open(page);
    await open(other.page);
    await expect(friend(page)).toContainText(other.username);
    await expectAccessible(page, errors);

    await press(page, 'Remove Sam Taster');
    const question = page.getByRole('alertdialog', { name: 'Remove Sam Taster?' });
    await expect(question).toContainText("Neither of you sees the other's stash, wishlist or news anymore.");
    await expect(question.getByRole('button', { name: 'Cancel' })).toBeFocused();
    await expectAccessible(page, errors);
    await page.keyboard.press('Escape');
    await expect(question).toBeHidden();
    await expect(page.getByRole('button', { name: 'Remove Sam Taster' })).toBeFocused();
    await expect(friend(page)).toHaveCount(1);

    await press(page, 'Remove Sam Taster');
    await confirm(page);
    await expect(status(page)).toHaveText('Sam Taster is off your friends list.');
    await expect(status(page)).toBeFocused();
    await expect(friend(page)).toHaveCount(0);
    await expect(page.getByTestId('friends-empty')).toBeVisible();

    // Their page is from before. What they try there changes nothing, and shows how it is now.
    await press(other.page, 'Remove Sam Taster');
    await confirm(other.page);
    await expect(status(other.page)).toHaveText('That was removed already, so nothing was changed.');
    await expect(friend(other.page)).toHaveCount(0);
    await expect(other.page.getByRole('alertdialog')).toHaveCount(0);
    await other.page.context().close();
});

test('story 8.3: blocking a friend, and unblocking them from the list', async ({ page, browser }) => {
    const errors = collectConsoleErrors(page);
    const me = await signUpWithUsername(page);
    const other = await another(browser);
    befriend(other.email, me.email);
    await open(page);
    await press(page, 'Block Sam Taster');
    await expect(page.getByRole('alertdialog', { name: 'Block Sam Taster?' })).toContainText("They aren't told.");
    await confirm(page);
    await expect(status(page)).toContainText('Sam Taster is blocked.');
    await expect(friend(page)).toHaveCount(0);
    await expect(page.getByTestId('blocked-person')).toContainText(other.username);
    for (const colorScheme of ['light', 'dark'] as const) {
        await page.emulateMedia({ colorScheme });
        await expectAccessible(page, errors);
    }
    await page.setViewportSize({ width: 320, height: 640 });
    await expectNoSidewaysScroll(page);

    await other.page.goto(`/add/${me.username}`);
    await expect(other.page.getByTestId('nobody')).toHaveText('Nobody here has that username.');
    await press(page, `Unblock ${other.username}`);
    await expect(status(page)).toHaveText("Unblocked. You aren't friends again until one of you asks.");
    await expect(page.getByTestId('blocked')).toHaveCount(0);
    await other.page.reload();
    await expect(other.page.getByTestId('ask')).toBeVisible();
    await other.page.context().close();
});

test('story 8.3: a waiting request gives Friends a dot, also in words, and can be blocked', async ({
    page,
    browser,
}) => {
    const me = await signUpWithUsername(page);
    const other = await another(browser);
    await page.goto('/catalog');
    const nav = page.getByRole('navigation', { name: 'Main' });
    await expect(nav.getByRole('link', { name: 'Friends', exact: true })).toBeVisible();
    await expect(nav.getByTestId('friends-dot')).toHaveCount(0);

    await other.page.goto(`/add/${me.username}`);
    await other.page.getByTestId('ask').click();
    await expect(other.page.getByTestId('person')).toContainText('Requested');
    await page.reload();
    await expect(nav.getByRole('link', { name: /^Friends ?, something new$/ })).toBeVisible();
    await expect(nav.getByTestId('friends-dot')).toBeVisible();

    await nav.getByRole('link', { name: /something new/ }).click();
    await press(page, 'Block Sam Taster');
    await expect(page.getByRole('alertdialog')).toContainText('Their request goes away.');
    await page.setViewportSize({ width: 320, height: 640 });
    await expectNoSidewaysScroll(page);
    await confirm(page);
    await expect(page.getByTestId('requests')).toHaveCount(0);
    await expect(nav.getByTestId('friends-dot')).toHaveCount(0);
    await other.page.context().close();
});

for (const first of ['block', 'accept'] as const) {
    test(`story 8.3: blocking while the other one accepts ends as blocked, with ${first} first`, async ({
        page,
        browser,
    }) => {
        // I asked them, and they block me from one tab while they accept from another.
        const me = await signUpWithUsername(page);
        const other = await another(browser);
        await page.goto(`/add/${other.username}`);
        await page.getByTestId('ask').click();
        await expect(page.getByTestId('person')).toContainText('Requested');
        const tab = await other.page.context().newPage();
        await open(other.page);
        await open(tab);
        await press(tab, 'Block Sam Taster');

        const held = await holdUp(me.email);
        const taps = { block: () => confirm(tab), accept: () => press(other.page, 'Accept Sam Taster') };
        await taps[first]();
        await expect.poll(held.waiting).toBe(1);
        await taps[first === 'block' ? 'accept' : 'block']();
        await expect.poll(held.waiting).toBe(2);
        await held.release();

        // Not the messages: two tabs of one person that change something at the same moment can swap those.
        await expect(tab.getByTestId('blocked-person')).toHaveCount(1);
        await expect(tab.getByTestId('request-problem')).toBeEmpty();
        await expect(other.page.getByTestId('request')).toHaveCount(0);
        await expect(other.page.getByTestId('request-problem')).toBeEmpty();
        await open(other.page);
        await expect(friend(other.page)).toHaveCount(0);
        await expect(other.page.getByTestId('blocked-person')).toHaveCount(1);
        await page.reload();
        await expect(page.getByTestId('nobody')).toHaveText('Nobody here has that username.');
        const between = `select count(*) from friendships join users on users.id in (low_user_id, high_user_id)
            where email = :'email'`;
        expect(sql(between, { email: me.email })).toBe('0');
        await other.page.context().close();
    });
}
