import { spawn } from 'node:child_process';
import { once } from 'node:events';
import { expect, test, type Browser, type Page } from '@playwright/test';

import { befriend, newUsername, signUpWithUsername, sql } from './friends-support';
import {
    collectConsoleErrors,
    expectAccessible,
    expectNoSidewaysScroll,
    fillSignUp,
    logInAsDemo,
    newAccount,
} from './support';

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

const ask = (page: Page) => page.getByTestId('ask');

test('story 8.2: search by the first letters, ask in one tap, and be accepted', async ({ page, browser }) => {
    const errors = collectConsoleErrors(page);
    const me = await signUpWithUsername(page);
    const other = await another(browser);

    await page.goto('/friends');
    await page.getByRole('link', { name: 'Search for a username' }).click();
    const search = page.getByLabel('Search by username');
    await expect(search).toBeFocused();
    await search.pressSequentially(other.username.slice(0, 2));
    await expect(page.getByTestId('result-count')).toHaveText('Type at least 3 letters.');
    // All test people start with "t_".
    await search.pressSequentially(other.username.slice(2));
    const found = page.getByTestId('person');
    await expect(found).toHaveText(`${other.username}Add`);
    await expectAccessible(page, errors);

    await ask(page).click();
    await expect(page.getByTestId('status')).toHaveText(
        `You asked ${other.username}. You're friends once they accept.`,
    );
    await expect(page.getByTestId('status')).toBeFocused();
    await expect(found).toContainText('Requested');
    await expect(search).toHaveValue(other.username);
    await expectAccessible(page, errors);
    await page.setViewportSize({ width: 320, height: 640 });
    await expectNoSidewaysScroll(page);

    await other.page.goto('/friends');
    const request = other.page.getByTestId('request');
    await expect(request).toContainText('Sam Taster');
    await expect(request).toContainText(me.username);
    await expectAccessible(other.page, []);
    await other.page.getByRole('button', { name: 'Accept Sam Taster' }).click();
    await expect(other.page.getByTestId('status')).toHaveText('You and Sam Taster are friends now.');
    await expect(request).toHaveCount(0);
    await expect(other.page.getByTestId('friends-empty')).toHaveCount(0);

    // My page still says Requested. Taking it back there doesn't end anything.
    await page.getByTestId('take-back').click();
    await expect(page.getByTestId('status')).toHaveText("You're friends already, so nothing was changed.");
    await expect(found).toHaveText(`${other.username}Friends`);
    await other.page.context().close();
});

test("story 8.2: declining isn't announced, and I can take it back and ask again", async ({ page, browser }) => {
    await signUpWithUsername(page);
    const other = await another(browser);
    await page.goto(`/add/${other.username}`);
    await expect(page.getByRole('heading', { level: 1, name: `Add ${other.username}` })).toBeVisible();
    await ask(page).click();
    await expect(page.getByTestId('person')).toContainText('Requested');

    await other.page.goto('/friends');
    const old = await other.page.context().newPage();
    await old.goto('/friends');
    await other.page.getByRole('button', { name: 'Decline Sam Taster' }).click();
    await expect(other.page.getByTestId('status')).toHaveText("Declined. They aren't told.");
    await expect(other.page.getByTestId('requests')).toHaveCount(0);

    // Another tab of theirs still showed it.
    await old.getByRole('button', { name: 'Accept Sam Taster' }).click();
    await expect(old.getByTestId('status')).toHaveText('That was removed already, so nothing was changed.');
    await expect(old.getByTestId('request-problem')).toBeEmpty();
    await expect(old.getByTestId('requests')).toHaveCount(0);

    await page.reload();
    await expect(page.getByTestId('person')).toContainText('Requested');
    await page.getByTestId('take-back').click();
    await expect(page.getByTestId('status')).toHaveText('Your request is taken back. You can ask again.');
    await ask(page).click();
    await expect(page.getByTestId('person')).toContainText('Requested');
    await other.page.reload();
    await expect(other.page.getByRole('heading', { level: 1, name: 'Friends' })).toBeVisible();
    await expect(other.page.getByTestId('requests')).toHaveCount(0);
    await other.page.context().close();
});

test('story 8.2: two people who ask at the same moment are friends', async ({ page, browser }) => {
    const me = await signUpWithUsername(page);
    const other = await another(browser);
    await page.goto(`/add/${other.username}`);
    await other.page.goto(`/add/${me.username}`);

    const held = await holdUp(me.email);
    await Promise.all([ask(page).click(), ask(other.page).click()]);
    await expect.poll(held.waiting).toBe(2);
    await held.release();

    for (const person of [page, other.page]) {
        // One of the two was first, and heard that they asked.
        await expect(person.getByTestId('status')).toHaveText(/^You (asked|and) /);
        await expect(person.getByTestId('request-problem')).toBeEmpty();
        await person.reload();
        await expect(person.getByTestId('person')).toContainText("You're friends.");
    }
    await other.page.context().close();
});

test('story 8.2: a share link to nobody, to myself, and to someone while I have no username', async ({
    page,
    browser,
}) => {
    const errors = collectConsoleErrors(page);
    const other = await another(browser);
    await logInAsDemo(page);
    await page.goto(`/add/${newUsername()}`);
    await expect(page.getByTestId('nobody')).toHaveText('Nobody here has that username.');
    await expectAccessible(page, errors);
    await page.goto(`/add/${other.username}`);
    await expect(page.getByText(`Pick a username first, so ${other.username} can see who asks.`)).toBeVisible();
    await expect(ask(page)).toHaveCount(0);

    await other.page.goto(`/add/${other.username.toUpperCase()}`);
    await expect(other.page.getByTestId('nobody')).toContainText('This is your own link.');
    await other.page.context().close();
});

test('story 8.2: Share opens the share menu, or copies the link', async ({ page }) => {
    await page.addInitScript(() => {
        const shared: string[] = [];
        Object.assign(window, { shared });
        const menu = { value: async ({ url }: { url: string }) => void shared.push(url), configurable: true };
        Object.defineProperty(Navigator.prototype, 'share', menu);
        Object.defineProperty(navigator, 'clipboard', {
            value: { writeText: async (text: string) => void shared.push(`copied ${text}`) },
            configurable: true,
        });
    });
    const { username } = await signUpWithUsername(page);
    await page.goto('/friends');
    const link = (await page.getByTestId('share-link').textContent())!;
    expect(link).toMatch(new RegExp(`^https?://.+/add/${username}$`));
    const shared = () => page.evaluate(() => (window as unknown as { shared: string[] }).shared);

    await page.getByTestId('share').click();
    await expect.poll(shared).toEqual([link]);
    await expect(page.getByTestId('share-outcome')).toBeEmpty();

    await page.evaluate(() => delete (Navigator.prototype as { share?: unknown }).share);
    await page.getByTestId('share').click();
    await expect(page.getByTestId('share-outcome')).toHaveText('Link copied.');
    expect(await shared()).toEqual([link, `copied ${link}`]);
});

test('story 8.2: a guest who logs in, or signs up, lands on the link', async ({ page, browser }) => {
    const other = await another(browser);
    await page.goto(`/add/${other.username}`);
    await expect(page).toHaveURL(/\/login$/);
    await page.getByLabel('Email', { exact: true }).fill('demo2@example.test');
    await page.getByLabel('Password', { exact: true }).fill('password');
    await page.getByTestId('login-submit').click();
    await expect(page).toHaveURL(new RegExp(`/add/${other.username}$`));
    await expect(page.getByRole('heading', { level: 1, name: `Add ${other.username}` })).toBeVisible();

    const guest = await (await browser.newContext()).newPage();
    await guest.goto(`/add/${other.username}`);
    await expect(guest).toHaveURL(/\/login$/);
    await fillSignUp(guest, newAccount());
    await guest.getByTestId('register-submit').click();
    await expect(guest).toHaveURL(new RegExp(`/add/${other.username}$`));
    await expect(guest.getByRole('heading', { level: 1, name: `Add ${other.username}` })).toBeVisible();
    await guest.context().close();
    await other.page.context().close();
});

test('story 8.2: someone who asked me is one tap away on their link', async ({ page, browser }) => {
    const me = await signUpWithUsername(page);
    const other = await another(browser);
    await other.page.goto(`/add/${me.username}`);
    await ask(other.page).click();
    await expect(other.page.getByTestId('person')).toContainText('Requested');

    await page.goto(`/friends/find?q=${other.username}`);
    await page.getByRole('button', { name: `Accept ${other.username}` }).click();
    await expect(page.getByTestId('person')).toHaveText(`${other.username}Friends`);

    // Friends already, by the time an old page asks.
    const third = await another(browser);
    await page.goto(`/add/${third.username}`);
    befriend(me.email, third.email);
    await ask(page).click();
    await expect(page.getByTestId('person')).toContainText("You're friends.");
    for (const { page: elsewhere } of [other, third]) await elsewhere.context().close();
});
