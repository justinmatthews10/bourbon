import { expect, test, type Page } from '@playwright/test';

import { addBottles, openBourbon, signUpNew } from './support';

const CHANGED = 'This bottle changed after you opened the page';
const price = (page: Page) => page.getByLabel('Price you paid, in dollars');
const size = (page: Page) => page.getByLabel('Bottle size');
const save = (page: Page) => page.getByTestId('bottle-submit').click();

async function addPhoto(page: Page) {
    await page.getByTestId('photo-file').setInputFiles('tests/fixtures/photos/bottle.jpg');
    await expect(page.getByTestId('status')).toHaveText('Your photo is saved.');
}

async function changeSize(tab: Page, address: string, ml: string) {
    await tab.goto(address);
    await size(tab).selectOption(ml);
    await save(tab);
    await expect(tab.getByTestId('status')).toHaveText('The bottle is saved.');
}

async function mistypePrice(page: Page) {
    await price(page).fill('lots');
    await save(page);
    await expect(page.getByText('Enter an amount from 0').first()).toBeVisible();
}

async function expectRefused(page: Page) {
    await expect(page.getByTestId('form-error')).toContainText(CHANGED);
    await expect(price(page)).toHaveValue('45');
}

async function expectSaved(page: Page) {
    await expect(page.getByTestId('status')).toHaveText('The bottle is saved.');
    await expect(page.getByTestId('bottle')).toContainText('$45.00');
}

test.beforeEach(async ({ page }) => {
    await signUpNew(page);
    await openBourbon(page, 'Lantern Moth Barrel');
    await addBottles(page);
    await page.getByRole('link', { name: /^Change or remove/ }).click();
    await expect(page.getByTestId('bottle-form')).toBeVisible();
});

test('story 2.8 regression: a typing mistake in an old tab still finds the newer change', async ({ page, context }) => {
    const other = await context.newPage();
    await changeSize(other, page.url(), '1750');
    await mistypePrice(page);
    await price(page).fill('45');
    await save(page);
    await expectRefused(page);

    // They know now. A change after that is news again, also when a photo is added in between.
    await changeSize(other, page.url(), '1000');
    await addPhoto(page);
    await save(page);
    await expectRefused(page);
    await save(page);
    await expectSaved(page);
});

test('story 2.8 regression: a photo added in an old tab still finds the newer change', async ({ page, context }) => {
    const other = await context.newPage();
    await changeSize(other, page.url(), '1750');
    await addPhoto(page);
    await price(page).fill('45');
    await save(page);
    await expectRefused(page);
    await other.reload();
    await expect(other.getByTestId('bottle')).toContainText('1750 ml');
});

test('story 2.8 regression: an old tab with a new photo does not remove a changed bottle', async ({
    page,
    context,
}) => {
    await changeSize(await context.newPage(), page.url(), '1750');
    await addPhoto(page);
    await page.getByTestId('remove-bottle').click();
    await page.getByTestId('remove-bottle-confirm').click();
    await expect(page.getByTestId('status')).toContainText("so it wasn't removed");
    await expect(page.getByTestId('bottle')).toContainText('1750 ml');
});

test('story 2.8 regression: their own mistake and photo do not get in the way of saving', async ({ page }) => {
    await mistypePrice(page);
    await addPhoto(page);
    await price(page).fill('45');
    await save(page);
    await expectSaved(page);
});

test('story 2.8 regression: after any number of newer changes, saving again still works', async ({ page, context }) => {
    const other = await context.newPage();
    await price(page).fill('45');
    for (const ml of ['1750', '1000', '375']) {
        await changeSize(other, page.url(), ml);
        const answered = page.waitForResponse((response) => response.request().method() === 'GET');
        await save(page);
        await (await answered).finished();
        await expectRefused(page);
        await expect(page.getByTestId('bottle-submit')).toBeEnabled();
    }
    await save(page);
    await expectSaved(page);
});
