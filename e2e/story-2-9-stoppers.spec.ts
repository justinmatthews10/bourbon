import { expect, test, type Browser, type Page } from '@playwright/test';

import { anotherPhone, befriend, sql } from './friends-support';
import {
    addBottles,
    collectConsoleErrors,
    expectAccessible,
    expectNoSidewaysScroll,
    newAccount,
    openBourbon,
    signUpNew,
} from './support';

const NAME = "Blanton's Made-Up Barrel";

/** One for all of these tests, because the catalog's own tests count its pages. */
test.beforeAll(() => {
    sql(
        `begin;
        select pg_advisory_xact_lock(8);
        insert into products (name, brand, distillery_name, styles, proof, status, availability, created_at, updated_at)
        select :'name', 'Blanton''s', 'Made-Up Hollow', '["straight_bourbon"]', 93, 'approved', 'allocated', now(), now()
        where not exists (select 1 from products where name = :'name');
        commit;`,
        { name: NAME },
    );
});

/** Someone new with one sealed bottle for each of these letters. */
async function withLetters(page: Page, letters: string[]) {
    const account = newAccount();
    await signUpNew(page, account);
    await openBourbon(page, NAME);
    await addBottles(page, letters.length);
    for (const letter of letters)
        sql(
            `update bottles set stopper_letter = :'letter' where id = (
                select min(bottles.id) from bottles join users on users.id = user_id
                where email = :'email' and stopper_letter is null)`,
            { letter, email: account.email },
        );

    return account;
}

const slot = (page: Page) => page.getByTestId('slot');
const set = (page: Page) => page.getByTestId('stopper-set');
const note = (page: Page) => page.getByTestId('stopper-note');
const stopper = (page: Page, name: string) => set(page).getByRole('button', { name });
const picked = (page: Page) => page.getByTestId('stopper-result');

async function openDetails(page: Page) {
    await page.goto('/shelf');
    await page.getByRole('button', { name: 'Grid', exact: true }).click();
    await slot(page).click();
}

test('story 2.9: a letter picked with a new bottle starts the set', async ({ page }) => {
    const errors = collectConsoleErrors(page);
    await signUpNew(page);
    await openBourbon(page, NAME);
    await page.getByRole('link', { name: 'Add bottle' }).click();
    await expect(picked(page)).toHaveText('You can add the letter later.');
    await page.getByRole('radio', { name: 'second N, need it' }).check();
    await expect(picked(page)).toHaveText('New letter. That makes 1 of 8.');
    await expectNoSidewaysScroll(page);
    await expectAccessible(page, errors);
    await page.getByTestId('add-submit').click();
    await expect(page.getByTestId('status')).toHaveText(`Added ${NAME} to your stash.`);
    await expect(page.getByText('Stopper second N')).toBeVisible();

    await openDetails(page);
    await expect(slot(page)).toHaveAccessibleName(`${NAME}, Epic, Owned · 1 sealed, stoppers 1 of 8`);
    await expect(set(page).getByRole('heading')).toHaveText("Blanton's stoppers (1 of 8)");
    await expect(note(page)).toHaveText('Still to find: B, L, A, N, T, O and S.');
    await stopper(page, 'Second N, found').click();
    await expect(note(page)).toHaveText(`Second N: from ${NAME}, sealed.`);
    await stopper(page, 'S, not found yet').click();
    await expect(note(page)).toHaveText('S: not found yet.');
});

test('story 2.9: the picker works with the arrow keys, and knows a spare', async ({ page }) => {
    await withLetters(page, ['B']);
    await openBourbon(page, NAME);
    await page.getByRole('link', { name: 'Add bottle' }).click();
    // Not with an arrow from "Not sure yet": it's the last one, and Safari doesn't go round to the first.
    await page.getByRole('radio', { name: 'B, have it' }).focus();
    await page.keyboard.press('Space');
    await expect(page.getByRole('radio', { name: 'B, have it' })).toBeChecked();
    await expect(picked(page)).toHaveText('You have this letter already, so it counts as a spare.');
    await page.keyboard.press('ArrowRight');
    await expect(page.getByRole('radio', { name: 'L, need it' })).toBeChecked();

    // Several bottles can't share a letter.
    await page.getByRole('button', { name: /^Add (release|price)/ }).click();
    await page.getByLabel('How many?').fill('2');
    await expect(page.getByTestId('stopper-picker')).toBeHidden();
    await page.getByTestId('add-submit').click();
    await expect(page.getByTestId('status')).toHaveText(`Added 2 bottles of ${NAME} to your stash.`);
});

test('story 2.9: the store lookup, the list and the details agree', async ({ page }) => {
    const errors = collectConsoleErrors(page);
    await withLetters(page, ['B', 'L', 'N', 'T', 'O', 'O']);
    await page.goto('/shelf');
    await expect(page.getByTestId('stopper-count')).toHaveText('Stoppers: 5 of 8');
    await page.getByRole('searchbox').fill('blanton');
    await expect(page.getByTestId('stoppers-missing')).toHaveText('Stoppers: need A, second N and S');

    await openDetails(page);
    await expect(page.getByTestId('stopper-tag')).toHaveText('5/8');
    await expect(set(page)).toContainText('Spares: O.');
    await expect(page.getByTestId('stave')).toHaveCount(0);
    await expectAccessible(page, errors);
    await page.setViewportSize({ width: 320, height: 700 });
    await expectNoSidewaysScroll(page);
    await openBourbon(page, 'Ninth Fence');
    await page.getByRole('link', { name: 'Add bottle' }).click();
    await expect(page.getByTestId('add-submit')).toBeVisible();
    await expect(page.getByTestId('stopper-picker')).toHaveCount(0);
});

test('story 2.9: the last letter puts the set on the stave', async ({ page }) => {
    const errors = collectConsoleErrors(page);
    await withLetters(page, ['B', 'L', 'A', 'N', 'T', 'O', 'N:']);
    await openBourbon(page, NAME);
    await page.getByRole('link', { name: 'Add bottle' }).click();
    await page.getByRole('radio', { name: 'S, need it', exact: true }).check();
    await expect(picked(page)).toHaveText('New letter. That completes the set.');
    await page.getByTestId('add-submit').click();
    await expect(page.getByTestId('status')).toHaveText(`Added ${NAME} to your stash.`);

    await openDetails(page);
    await expect(set(page).getByRole('heading')).toHaveText("Blanton's set complete");
    await expect(page.getByTestId('stave')).toBeVisible();
    await expect(note(page)).toHaveText('All eight letters.');
    await expectAccessible(page, errors);
    await page.goto('/shelf?q=blanton');
    await expect(page.getByTestId('shelf-result')).toHaveCount(1);
    await expect(page.getByTestId('stoppers-missing')).toHaveCount(0);
});

test('story 2.9: a letter can be changed on the page of its bottle', async ({ page }) => {
    await withLetters(page, ['B']);
    await openBourbon(page, NAME);
    await page.getByRole('link', { name: /^Change/ }).click();
    await expect(page.getByRole('radio', { name: 'B, have it' })).toBeChecked();
    await expect(picked(page)).toHaveText('The letter saved for this bottle.');
    await page.getByRole('radio', { name: 'T, need it' }).check();
    await page.getByTestId('bottle-submit').click();
    await expect(page.getByTestId('status')).toHaveText('The bottle is saved.');
    await expect(page.getByText('Stopper T')).toBeVisible();
});

test('story 2.9: a letter waits while several bottles are added at once', async ({ page }) => {
    await signUpNew(page);
    await openBourbon(page, NAME);
    await page.getByRole('link', { name: 'Add bottle' }).click();
    const picker = page.getByTestId('stopper-picker');
    await page.getByRole('radio', { name: 'L, need it' }).check();
    await page.getByRole('button', { name: /^Add (release|price)/ }).click();
    await page.getByLabel('How many?').fill('2');
    await expect(picker).toBeHidden();
    await expect(page.getByText('Each bottle has its own letter.')).toBeVisible();
    await page.getByLabel('How many?').fill('1');
    await expect(page.getByRole('radio', { name: 'L, need it' })).toBeChecked();

    await page.getByLabel('How many?').fill('2');
    await page.getByRole('radio', { name: /^Wishlist/ }).check();
    await page.getByRole('radio', { name: /^Owned/ }).check();
    await expect(picker).toBeVisible();
    await page.getByRole('radio', { name: 'L, need it' }).check();
    await page.getByRole('button', { name: /^Add (release|price)/ }).click();
    await page.getByLabel('How many?').fill('2');
    await page.getByTestId('add-submit').click();
    await expect(page.getByTestId('status')).toContainText('2');
    await expect(page.getByText('Stopper L')).toHaveCount(0);
});

test('story 2.9: a friend sees the letters of sealed and open bottles', async ({ page, browser }) => {
    const account = await withLetters(page, ['B', 'L']);
    sql(
        `update bottles set status = 'finished', finished_on = '2026-04-02'
        where stopper_letter = 'L' and user_id = (select id from users where email = :'email')`,
        { email: account.email },
    );
    const friend = await friendOf(browser, account.email);
    await friend.getByRole('button', { name: 'Grid', exact: true }).click();
    await slot(friend).click();
    await expect(set(friend).getByRole('heading')).toHaveText("Blanton's stoppers (1 of 8)");
    await expect(set(friend)).toContainText('Only from their sealed and open bottles.');
    await expect(stopper(friend, 'L, not found yet')).toBeVisible();
    await friend.context().close();
});

/** Someone else, with this person's stash open. */
async function friendOf(browser: Browser, email: string) {
    const [friend, account] = [await anotherPhone(browser), newAccount()];
    await signUpNew(friend, account);
    befriend(account.email, email);
    await friend.goto(`/friends/${sql("select id from users where email = :'email'", { email })}`);

    return friend;
}
