import { expect, test, type Page } from '@playwright/test';

import { newUsername, sql } from './friends-support';
import { collectConsoleErrors, expectAccessible, expectNoSidewaysScroll, newAccount, signUpNew } from './support';

const usernameField = (page: Page) => page.getByLabel('Username', { exact: true });
const save = (page: Page) => page.getByTestId('friend-settings-submit').click();
/** On What friends see, where the username has a form of its own. */
const change = (page: Page) => page.getByRole('button', { name: 'Change your username' }).click();
const saveUsername = (page: Page) => page.getByTestId('username-form-submit').click();
const saved = 'Your username and what friends see are saved.';

/** Stash, wishlist and notes. */
async function expectSwitches(page: Page, on: [boolean, boolean, boolean]) {
    for (const [index, label] of ['Your stash', 'Your wishlist', 'Your written notes'].entries())
        await expect(page.getByRole('checkbox', { name: label, exact: true })).toBeChecked({ checked: on[index] });
}

test('story 8.1: pick a username on Friends, then change and remove it on What friends see', async ({ page }) => {
    const errors = collectConsoleErrors(page);
    const username = newUsername();
    await signUpNew(page);
    await page.goto('/friends');

    await test.step('the first time, with notes off', async () => {
        await expect(page.getByRole('heading', { name: 'Pick a username' })).toBeVisible();
        await expect(usernameField(page)).toHaveValue('');
        await expectSwitches(page, [true, true, false]);
        for (const colorScheme of ['light', 'dark'] as const) {
            await page.emulateMedia({ colorScheme });
            await expectAccessible(page, errors);
        }
        const before = page.viewportSize()!;
        await page.setViewportSize({ width: 320, height: 640 });
        await expectNoSidewaysScroll(page);
        await page.setViewportSize(before);
    });

    await test.step('a refused name keeps what was filled in', async () => {
        await usernameField(page).fill('bourbon_rack');
        await page.getByText('Your wishlist', { exact: true }).click();
        await save(page);
        await expect(page.getByTestId('username-error')).toHaveText("That username can't be used here. Try another.");
        await expect(usernameField(page)).toBeFocused();
        await expect(usernameField(page)).toHaveValue('bourbon_rack');
        await expectSwitches(page, [true, false, false]);
    });

    await test.step('saving stays on Friends, where the form is no longer needed', async () => {
        await usernameField(page).fill(username);
        await save(page);
        await expect(page.getByTestId('status')).toHaveText(saved);
        await expect(page).toHaveURL('/friends');
        await expect(usernameField(page)).toHaveCount(0);
    });

    await test.step('the profile leads to where it is, and saving stays there', async () => {
        await page.goto('/profile');
        await expect(page.getByRole('checkbox')).toHaveCount(0);
        await page.getByTestId('what-friends-see').click();
        await expect(page).toHaveURL('/friends/sharing');
        await expect(page.getByTestId('your-username')).toContainText(`@${username}`);
        await expectSwitches(page, [true, false, false]);
        await expectAccessible(page, errors);

        await page.getByRole('checkbox', { name: 'Your written notes' }).press('Space');
        await save(page);
        await expect(page.getByTestId('status')).toHaveText('What friends see is saved.');
        await expect(page).toHaveURL('/friends/sharing');
        await change(page);
        await expect(usernameField(page)).toHaveValue(username);
        await usernameField(page).fill(username.toUpperCase());
        await saveUsername(page);
        await expect(page.getByTestId('status')).toHaveText(saved);
        await expect(page).toHaveURL('/friends/sharing');
        await page.reload();
        await expect(page.getByTestId('your-username')).toContainText(`@${username.toUpperCase()}`);
        await expectSwitches(page, [true, false, true]);
    });

    await test.step('an empty one removes it', async () => {
        await change(page);
        await usernameField(page).fill('');
        await saveUsername(page);
        await expect(page.getByTestId('status')).toHaveText(
            'Saved. Without a username, nobody can find you or ask you.',
        );
        await expect(page.getByRole('heading', { name: 'Pick a username' })).toBeVisible();
        await page.goto('/friends');
        await expect(usernameField(page)).toHaveValue('');
    });
});

test('story 8.1: two people pick the same name at the same moment, and one gets it', async ({ page, browser }) => {
    const username = newUsername();
    const context = await browser.newContext();
    const people = [page, await context.newPage()];
    for (const person of people) {
        await signUpNew(person, newAccount());
        await person.goto('/friends');
        await usernameField(person).fill(username);
    }
    await Promise.all(people.map(save));

    const taken = (person: Page) => person.getByTestId('username-error').filter({ hasText: 'That username is taken.' });
    for (const person of people)
        await expect(person.getByTestId('status').filter({ hasText: saved }).or(taken(person))).toBeVisible();
    expect(await Promise.all(people.map((person) => taken(person).count()))).toEqual(expect.arrayContaining([0, 1]));
    expect(sql("select count(*) from users where username = :'username'", { username })).toBe('1');
    await context.close();
});
