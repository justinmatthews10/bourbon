import { expect, test, type Page, type Route } from '@playwright/test';

import { addBottles, openBourbon, signUpNew } from './support';

const SEARCHED = 'Lantern Moth Barrel';
const TAPPED = 'Marble Goose Wheated';
const box = (page: Page) => page.getByRole('searchbox');
const count = (page: Page) => page.getByTestId('match-count');
const rows = (page: Page) => page.getByTestId('shelf-row');
const sort = (page: Page) => page.getByLabel('Sort', { exact: true });
const status = (page: Page) => page.getByTestId('status');
const tap = (page: Page, button: RegExp) =>
    rows(page).filter({ hasText: TAPPED }).getByRole('button', { name: button }).click();
const asked = (page: Page) => Object.fromEntries(new URL(page.url()).searchParams);

/** The next thing asked of the stash gets no answer. */
async function chooseSlowly(page: Page, choose: () => Promise<unknown>) {
    let reached = () => {};
    const sent = new Promise<void>((done) => (reached = done));
    await page.route(
        (url) => url.pathname.startsWith('/shelf'),
        () => reached(),
        { times: 1 },
    );
    await choose();
    await sent;
}

/** The message stays, with its Undo, although the list was asked for again. */
async function expectSaid(page: Page, words: string) {
    await expect(status(page)).toContainText(words);
    await expect(page.getByTestId('undo')).toBeVisible();
}

async function expectSearched(page: Page) {
    await expect(count(page)).toHaveText('1 whiskey matches "lantern"');
    await expect(page.getByTestId('shelf-result')).toContainText(SEARCHED);
    await expect(box(page)).toHaveValue('lantern');
    expect(asked(page)).toEqual({ q: 'lantern' });
}

test.beforeEach(async ({ page }) => {
    await signUpNew(page);
    for (const name of [SEARCHED, TAPPED]) {
        await openBourbon(page, name);
        await addBottles(page);
    }
    await page.goto('/shelf');
    await expect(rows(page)).toHaveCount(2);
});

test('story 2.7 regression: opening a bottle while a search loads keeps the search', async ({ page }) => {
    await chooseSlowly(page, () => box(page).fill('lantern'));
    await tap(page, /^Open/);
    await expectSearched(page);
    await expectSaid(page, `${TAPPED} opened.`);
});

test('story 2.7 regression: finishing a bottle right after typing keeps the search', async ({ page }) => {
    await tap(page, /^Open/);
    await expect(status(page)).toContainText('opened.');
    await box(page).fill('lantern');
    await tap(page, /^Finish/);
    await expectSearched(page);
    await expectSaid(page, "It's under Finished now.");
});

test('story 2.7 regression: Undo while a search loads keeps the search', async ({ page }) => {
    await tap(page, /^Open/);
    await expect(status(page)).toContainText('opened.');
    await chooseSlowly(page, () => box(page).fill('lantern'));
    await page.getByTestId('undo').click();
    await expectSearched(page);
    await expect(status(page)).toContainText('Undone.');
});

test('story 2.7 regression: opening a bottle while a filter loads keeps the filter', async ({ page }) => {
    await page.getByRole('button', { name: /^Filters/ }).click();
    const bottles = page.getByLabel("Has a bottle that's");
    await chooseSlowly(page, () => bottles.selectOption('sealed'));
    await tap(page, /^Open/);
    await expect(count(page)).toHaveText('1 whiskey matches: Sealed bottles');
    await expect(rows(page)).toContainText(SEARCHED);
    await expect(bottles).toHaveValue('sealed');
    expect(asked(page)).toEqual({ status: 'sealed' });
    await expectSaid(page, `${TAPPED} opened.`);

    await page.goBack();
    await expect(rows(page)).toHaveCount(2);
    await expect(count(page)).toBeEmpty();
});

test('story 2.7 regression: opening a bottle while an order loads keeps the order', async ({ page }) => {
    await expect(rows(page).first()).toContainText(TAPPED);
    await chooseSlowly(page, () => sort(page).selectOption('name'));
    await tap(page, /^Open/);
    await expect(rows(page).first()).toContainText(SEARCHED);
    await expect(sort(page)).toHaveValue('name');
    await expectSaid(page, `${TAPPED} opened.`);
    await page.reload();
    await expect(sort(page)).toHaveValue('name');
});

test('story 2.7 regression: finishing a bottle while another tab loads goes on to that tab', async ({ page }) => {
    await tap(page, /^Open/);
    await expect(status(page)).toContainText('opened.');
    await chooseSlowly(page, () => page.getByRole('link', { name: /^Finished/ }).click());
    await tap(page, /^Finish/);
    await expect(page.locator('[aria-current=page]', { hasText: 'Finished' })).toBeVisible();
    await expect(rows(page)).toHaveCount(1);
    await expect(rows(page)).toContainText(TAPPED);
    expect(asked(page)).toEqual({ tab: 'finished' });
    await expectSaid(page, "It's under Finished now.");
});

const choices = {
    search: { choose: (page: Page) => box(page).fill('lantern'), address: { q: 'lantern' }, left: 'shelf-result' },
    filter: {
        choose: (page: Page) => page.getByLabel("Has a bottle that's").selectOption('sealed'),
        address: { status: 'sealed' },
        left: 'slot',
    },
    order: { choose: (page: Page) => sort(page).selectOption('name'), address: {}, left: 'slot' },
    tab: {
        choose: (page: Page) => page.getByRole('link', { name: /^Tasted/ }).click(),
        address: { tab: 'tasted' },
        left: 'shelf-empty',
    },
};

for (const [what, { choose, address, left }] of Object.entries(choices)) {
    test(`story 2.7 regression: opening a bottle in the desktop grid while the ${what} loads`, async ({ page }) => {
        await page.setViewportSize({ width: 1280, height: 800 });
        await page.getByRole('button', { name: /^Filters/ }).click();
        await page.getByRole('button', { name: 'Grid', exact: true }).click();
        await page.locator(`[data-testid=slot][aria-label^="${TAPPED}"]`).click();
        await chooseSlowly(page, () => choose(page));
        await page.getByRole('button', { name: `Open: ${TAPPED}` }).click();
        await expectSaid(page, `${TAPPED} opened.`);
        await expect.poll(() => asked(page)).toEqual(address);
        await expect(page.getByTestId(left).first()).toBeVisible();
        if (what === 'order')
            await expect(page.getByTestId('slot').first()).toHaveAttribute('aria-label', /^Lantern Moth/);
        else await expect(page.getByTestId('slot')).toHaveCount(what === 'filter' ? 1 : 0);
    });
}

for (const undoing of [false, true]) {
    test(`story 2.7 regression: an order chosen while ${undoing ? 'Undo' : 'a tap'} is saved still says what happened`, async ({
        page,
    }) => {
        if (undoing) {
            await tap(page, /^Open/);
            await expect(status(page)).toContainText('opened.');
        }
        let saved = () => {};
        const reached = new Promise<void>((done) => (saved = done));
        // The server does it, and its answer never gets here.
        const loseAnswer = async (route: Route) => {
            await route.fetch({ maxRedirects: 0 });
            saved();
        };
        await page.route('**/bottles/*/status', loseAnswer, { times: 1 });
        if (undoing) await page.getByTestId('undo').click();
        else await tap(page, /^Open/);
        await reached;
        await sort(page).selectOption('name');
        await expect(rows(page).first()).toContainText(SEARCHED);
        await expect(status(page)).toContainText(undoing ? 'Undone.' : `${TAPPED} opened.`);
        await expect(page.getByTestId('undo')).toHaveCount(undoing ? 0 : 1);
        await expect(rows(page).last()).toContainText(undoing ? '1 sealed' : '1 open');
    });
}

test('story 2.7 regression: a tap that got no answer says so', async ({ page }) => {
    await page.route('**/bottles/*/status', (route) => route.abort());
    await tap(page, /^Open/);
    await expect(page.getByTestId('request-problem')).toContainText("Couldn't reach Bourbon Rack.");
    await expect(rows(page)).toHaveCount(2);
});
