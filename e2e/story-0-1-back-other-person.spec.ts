import { expect, test, type Page } from '@playwright/test';

import { logIn, logInAsDemo, newAccount, signUp } from './support';

const FIRST = 'Second Demo User';
const SECOND = 'Admin User';

const catalogLink = (page: Page) => page.getByRole('link', { name: 'Catalog', exact: true });
const appName = (page: Page) => page.getByRole('link', { name: 'Bourbon Rack', exact: true });

const expectPerson = (page: Page, name: string) =>
    expect(page.getByTestId('user-name')).toHaveAccessibleName(`${name}, your profile`);

/** This tab holds two of the first person's pages. Then someone else logs in from another tab. */
async function changePersonInAnotherTab(page: Page) {
    await logInAsDemo(page);
    await catalogLink(page).click();
    await expect(page.getByRole('heading', { name: 'Catalog' })).toBeVisible();
    await expectPerson(page, FIRST);

    const other = await page.context().newPage();
    await other.goto('/shelf');
    await other.getByTestId('logout').click();
    await expect(other.getByTestId('welcome')).toBeVisible();
    await logIn(other, 'admin@example.test');
    await other.close();
}

/** Records every name the page shows from now on, even for a moment. Reading `seen` later gives them all. */
async function recordNames(page: Page) {
    const seen: string[] = [];
    await page.exposeFunction('nameShown', (name: string) => seen.push(name));
    const watch = () => {
        const report = () => {
            const name = document.querySelector('[data-testid="user-name"]')?.getAttribute('aria-label');
            if (name) (window as unknown as { nameShown: (name: string) => void }).nameShown(name);
        };
        new MutationObserver(report).observe(document, { childList: true, subtree: true, attributes: true });
    };
    await page.addInitScript(watch);
    await page.evaluate(watch);

    return seen;
}

function recordVisits(page: Page) {
    const asked: string[] = [];
    page.on('request', (request) => {
        if (request.headers()['x-inertia'] || request.isNavigationRequest())
            asked.push(new URL(request.url()).pathname);
    });

    return asked;
}

test("sec: Back after someone else logged in from another tab doesn't show the first person's page", async ({
    page,
}) => {
    await changePersonInAnotherTab(page);
    await appName(page).click();
    await expect(page).toHaveURL(/\/shelf$/);
    await expectPerson(page, SECOND);
    const seen = await recordNames(page);

    await page.goBack();
    await expect(page.getByRole('heading', { name: 'Catalog' })).toBeVisible();
    await expectPerson(page, SECOND);
    await page.goBack();
    await expect(page.getByRole('heading', { name: 'Your stash', exact: true })).toBeVisible();
    await expectPerson(page, SECOND);
    expect(seen.filter((name) => name.includes(FIRST))).toEqual([]);
});

test("sec: Back is safe when the second person's first page here was opened by its address", async ({ page }) => {
    await changePersonInAnotherTab(page);
    await page.goto('/profile');
    await expectPerson(page, SECOND);
    const seen = await recordNames(page);

    await page.goBack();
    await expect(page.getByRole('heading', { name: 'Catalog' })).toBeVisible();
    await expectPerson(page, SECOND);
    await page.goBack();
    await expect(page.getByRole('heading', { name: 'Your stash', exact: true })).toBeVisible();
    await expectPerson(page, SECOND);
    expect(seen.filter((name) => name.includes(FIRST))).toEqual([]);
});

test("story 0.1: the second person's own pages come back without asking the server", async ({ page }) => {
    await changePersonInAnotherTab(page);
    await appName(page).click();
    await expectPerson(page, SECOND);
    await catalogLink(page).click();
    await expect(page.getByRole('heading', { name: 'Catalog' })).toBeVisible();

    const asked = recordVisits(page);
    await page.goBack();
    await expect(page.getByRole('heading', { name: 'Your stash', exact: true })).toBeVisible();
    await expectPerson(page, SECOND);
    expect(asked).toEqual([]);
});

test('story 0.1: changing your own name keeps your history', async ({ page }) => {
    await signUp(page, newAccount());
    await catalogLink(page).click();
    await expect(page.getByRole('heading', { name: 'Catalog' })).toBeVisible();
    await page.getByTestId('user-name').click();
    await page.getByLabel('Name', { exact: true }).fill('Robin Taster');
    await page.getByTestId('profile-form-submit').click();
    await expect(page.getByTestId('status')).toHaveText('Your name is saved.');
    await expectPerson(page, 'Robin Taster');

    // It asks for the page again, because the name is on it. The saved one is there before the answer.
    let answer = () => {};
    const held = new Promise<void>((done) => (answer = done));
    await page.route('**/catalog', async (route) => {
        await held;
        await route.continue();
    });
    await page.goBack();
    await expect(page.getByRole('heading', { name: 'Catalog' })).toBeVisible();
    answer();
    await expectPerson(page, 'Robin Taster');
});
