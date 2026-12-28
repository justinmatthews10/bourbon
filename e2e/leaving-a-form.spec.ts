import { expect, test, type Page } from '@playwright/test';

import { addBottles, openBourbon, rate, signUpNew, tapStars } from './support';

const QUESTION = 'Leave without saving? What you typed will be gone.';

/** Answers every question, and keeps what was asked. The browser's own questions have no text here. */
function answer(page: Page) {
    const asked: string[] = [];
    const answers = { asked, leave: false };
    page.on('dialog', (dialog) => {
        asked.push(dialog.type() === 'beforeunload' ? 'the browser' : dialog.message());
        void (answers.leave ? dialog.accept() : dialog.dismiss());
    });

    return answers;
}

const heading = (page: Page, name: string | RegExp) => expect(page.getByRole('heading', { name })).toBeVisible();
const backLink = (page: Page) => page.getByRole('link', { name: /^Back to/ });
/** Not `page.goBack`, which waits for a page that doesn't come when they stay. */
const goBack = (page: Page) => page.evaluate(() => window.history.back());

async function openAddBottle(page: Page) {
    await page.getByRole('link', { name: /^(Add bottle|Found it)$/ }).click();
    await page.getByRole('button', { name: /^Add (release|price)/ }).click();
}

async function openEditBottle(page: Page) {
    await addBottles(page);
    await page.getByRole('link', { name: /^Add a photo of this/ }).click();
    await heading(page, 'Change this bottle');
}

test.beforeEach(async ({ page }) => {
    await signUpNew(page);
    await openBourbon(page, 'Paper Heron');
});

test('leaving a form: a link asks, staying keeps the text, and leaving works', async ({ page }) => {
    const answers = answer(page);
    await openAddBottle(page);
    await page.getByLabel('Store').fill('Corner Shop');
    await backLink(page).click();
    expect(answers.asked).toEqual([QUESTION]);
    await expect(page.getByLabel('Store')).toHaveValue('Corner Shop');
    await expect(page).toHaveURL(/\/shelf\/create\?/);

    answers.leave = true;
    await backLink(page).click();
    await heading(page, 'Paper Heron');
    await expect(page.getByTestId('add-form')).toHaveCount(0);
    expect(answers.asked).toEqual([QUESTION, QUESTION]);
});

test('leaving a form: Back asks every time, staying keeps the page, and leaving works', async ({ page }) => {
    const answers = answer(page);
    await openEditBottle(page);
    const address = page.url();
    await page.getByLabel('Store').fill('Corner Shop');
    for (const times of [1, 2]) {
        await goBack(page);
        await expect.poll(() => answers.asked).toEqual(Array(times).fill(QUESTION));
        await expect(page).toHaveURL(address);
        await expect(page.getByLabel('Store')).toHaveValue('Corner Shop');
    }

    answers.leave = true;
    await goBack(page);
    await expect(page.getByTestId('bottle')).toBeVisible();
    await expect(page).toHaveURL(/\/catalog\/\d+$/);
    expect(answers.asked).toHaveLength(3);
    // Everything after it still works as before.
    await page.goForward();
    await heading(page, 'Change this bottle');
    await expect(page.getByLabel('Store')).toHaveValue('');
});

test('leaving a form: reloading and closing the tab ask', async ({ page }) => {
    const answers = answer(page);
    await openEditBottle(page);
    await page.getByLabel('Store').fill('Corner Shop');
    await page.evaluate(() => window.location.reload());
    await expect.poll(() => answers.asked).toEqual(['the browser']);
    await expect(page.getByLabel('Store')).toHaveValue('Corner Shop');
    await page.close({ runBeforeUnload: true });
    await expect.poll(() => answers.asked).toEqual(['the browser', 'the browser']);
    expect(page.isClosed()).toBe(false);
    await expect(page.getByLabel('Store')).toHaveValue('Corner Shop');
});

test('leaving a form: untouched, only opened, or changed back never asks', async ({ page }) => {
    const answers = answer(page);
    await rate(page, 3.5);
    await page
        .getByRole('link', { name: /^(Edit|Change)/ })
        .first()
        .click();
    await heading(page, 'Change a tasting');
    await page.getByRole('button', { name: 'Half a star more' }).click();
    await page.getByRole('button', { name: 'Half a star less' }).click();
    await page.getByTestId('add-notes').click();
    const sweet = page.getByRole('checkbox').first();
    await sweet.check();
    await sweet.uncheck();
    await page.getByLabel('Nose').fill('Honey');
    await page.getByLabel('Nose').fill('');
    await page.getByRole('link', { name: 'Cancel' }).click();
    await heading(page, 'Paper Heron');

    await openAddBottle(page);
    await goBack(page);
    await heading(page, 'Paper Heron');
    await openEditBottle(page);
    await page.reload();
    await backLink(page).click();
    await heading(page, 'Paper Heron');
    expect(answers.asked).toEqual([]);
});

test('leaving a form: only stars, or only a flavor, already count as changed', async ({ page }) => {
    const answers = answer(page);
    const catalog = page.getByRole('navigation', { name: 'Main' }).getByRole('link', { name: 'Catalog' });
    await page.getByTestId('rate').click();
    await tapStars(page, 4);
    await catalog.click();
    expect(answers.asked).toEqual([QUESTION]);
    await expect(page.getByTestId('stars-chosen')).toHaveText('4 of 5 stars');

    await page.getByTestId('tasting-submit').click();
    await expect(page.getByTestId('status')).toContainText('Rating saved.');
    await page
        .getByRole('link', { name: /^(Edit|Change)/ })
        .first()
        .click();
    await page.getByTestId('add-notes').click();
    await page.getByRole('checkbox').first().check();
    await catalog.click();
    expect(answers.asked).toEqual([QUESTION, QUESTION]);
    await expect(page.getByRole('checkbox').first()).toBeChecked();
});

test('leaving a form: saving never asks, and a refused save still counts as not saved', async ({ page }) => {
    const answers = answer(page);
    await openAddBottle(page);
    await page.getByLabel('Price you paid').fill('lots');
    await page.getByTestId('add-submit').click();
    await expect(page.getByTestId('price-error')).not.toBeEmpty();
    expect(answers.asked).toEqual([]);
    await backLink(page).click();
    expect(answers.asked).toEqual([QUESTION]);

    await page.getByLabel('Price you paid').fill('40');
    await page.getByTestId('add-submit').click();
    await expect(page.getByTestId('status')).toContainText('Added');
    await page.reload();
    await page.getByRole('link', { name: /^Add a photo of this/ }).click();
    await page.getByLabel('Store').fill('Corner Shop');
    await page.getByTestId('bottle-submit').click();
    await expect(page.getByTestId('status')).toHaveText('The bottle is saved.');
    await goBack(page);
    await heading(page, 'Change this bottle');
    expect(answers.asked).toEqual([QUESTION]);
});

test('leaving a form: saving a bottle that was removed elsewhere goes on without asking', async ({ page }) => {
    const answers = answer(page);
    await openEditBottle(page);
    await page.getByLabel('Store').fill('Corner Shop');
    const other = await page.context().newPage();
    await other.goto(page.url());
    await other.getByTestId('remove-bottle').click();
    await other.getByTestId('remove-bottle-confirm').click();
    await expect(other.getByTestId('status')).toContainText('The bottle is removed');

    await page.getByTestId('bottle-submit').click();
    await expect(page.getByTestId('status')).toHaveText('That was removed already, so nothing was changed.');
    expect(answers.asked).toEqual([]);
});

test('leaving a form: staying after all, because of the photo, still protects the text', async ({ page }) => {
    await openEditBottle(page);
    // The photo stays "sending".
    await page.route('http://127.0.0.1:8333/**', () => {});
    const asked: string[] = [];
    const answers = [true, false, false];
    page.on('dialog', (dialog) => {
        asked.push(dialog.message());
        void (answers.shift() ? dialog.accept() : dialog.dismiss());
    });
    await page.getByLabel('Store').fill('Corner Shop');
    await page.getByTestId('photo-file').setInputFiles('tests/fixtures/photos/bottle.jpg');
    await expect(page.getByText('Sending your photo…')).toBeVisible();

    await backLink(page).click();
    await expect.poll(() => asked).toEqual([QUESTION, "Your photo isn't saved yet. Leave anyway?"]);
    await backLink(page).click();
    await expect.poll(() => asked.slice(2)).toEqual([QUESTION]);
    await expect(page.getByLabel('Store')).toHaveValue('Corner Shop');
});

test('leaving a form: when the next page fails to load, the text is still protected', async ({ page }) => {
    await openEditBottle(page);
    const answers = answer(page);
    answers.leave = true;
    await page.getByLabel('Store').fill('Corner Shop');
    await page.route(/\/catalog\/\d+$/, (route) => route.abort(), { times: 1 });
    await backLink(page).click();
    await expect(page.getByTestId('request-problem')).not.toBeEmpty();

    answers.leave = false;
    await backLink(page).click();
    await expect.poll(() => answers.asked).toEqual([QUESTION, QUESTION]);
    await expect(page.getByLabel('Store')).toHaveValue('Corner Shop');
});

test('leaving a form: Back, reloading and closing ask about a photo that is still sending', async ({ page }) => {
    await openEditBottle(page);
    const answers = answer(page);
    await page.route('http://127.0.0.1:8333/**', () => {});
    const upload = page.waitForRequest('http://127.0.0.1:8333/**');
    await page.getByTestId('photo-file').setInputFiles('tests/fixtures/photos/bottle.jpg');
    await upload;
    await expect(page.getByText('Sending your photo…')).toBeVisible();

    const photoQuestion = "Your photo isn't saved yet. Leave anyway?";
    await goBack(page);
    await expect.poll(() => answers.asked).toEqual([photoQuestion]);
    await expect(page).toHaveURL(/\/bottles\/\d+\/edit/);
    await expect(page.getByText('Sending your photo…')).toBeVisible();
    await page.evaluate(() => window.location.reload());
    await expect.poll(() => answers.asked).toEqual([photoQuestion, 'the browser']);

    answers.leave = true;
    await goBack(page);
    await heading(page, 'Paper Heron');
    await expect(page).toHaveURL(/\/catalog\/\d+/);
});

test('leaving a form: only spaces typed is nothing to lose', async ({ page }) => {
    const answers = answer(page);
    await openEditBottle(page);
    await page.getByLabel('Store').fill('   ');
    await backLink(page).click();
    await heading(page, 'Paper Heron');
    expect(answers.asked).toEqual([]);
});

test('leaving a form: a save that interrupts a slow leave does not switch the question off', async ({ page }) => {
    await openEditBottle(page);
    const answers = answer(page);
    answers.leave = true;
    // The next page never arrives.
    await page.route(/\/catalog\/\d+$/, () => {});
    await page.getByLabel('Store').fill('x'.repeat(300));
    await backLink(page).click();
    await expect.poll(() => answers.asked).toEqual([QUESTION]);

    const saved = page.waitForResponse((response) => response.request().method() === 'PUT');
    await page.getByTestId('bottle-submit').click();
    await saved;
    await expect(page.getByTestId('bottle-submit')).toHaveText('Save');
    await expect(page.getByRole('heading', { name: 'Change this bottle' })).toBeVisible();

    answers.leave = false;
    await backLink(page).click();
    await expect.poll(() => answers.asked).toEqual([QUESTION, QUESTION]);
});
