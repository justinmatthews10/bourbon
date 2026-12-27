import { expect, test, type Page } from '@playwright/test';

import { addBottles, openBourbon, rate, signUpNew } from './support';

const NAME = 'Velvet Plough Bonded';
const GONE = 'That was removed already, so nothing was changed.';

async function removeFirstBottle(page: Page) {
    await page
        .getByRole('link', { name: /^Change or remove/ })
        .first()
        .click();
    await page.getByTestId('remove-bottle').click();
    await page.getByTestId('remove-bottle-confirm').click();
    await expect(page.getByTestId('status')).toContainText('The bottle is removed');
}

async function expectGoneOnBourbonPage(page: Page) {
    await expect(page.getByTestId('status')).toHaveText(GONE);
    await expect(page.getByTestId('status')).toBeFocused();
    await expect(page.getByTestId('status')).toBeInViewport();
    await expect(page.getByRole('heading', { level: 1 })).toHaveText(NAME);
    await expect(page.getByTestId('request-problem').filter({ hasText: /./ })).toHaveCount(0);
}

test.beforeEach(async ({ page }) => {
    await signUpNew(page);
    await openBourbon(page, NAME);
});

test('story 2.8 regression: Back to a bottle that was removed, then Save', async ({ page }) => {
    await addBottles(page, 2);
    await removeFirstBottle(page);
    await page.goBack();
    await page.getByLabel('Store').fill('Corner Shop');
    await page.getByTestId('bottle-submit').click();

    await expectGoneOnBourbonPage(page);
    await expect(page.getByTestId('bottle')).toHaveCount(1);
});

test('story 2.7 regression: opening a bottle that was removed in another tab', async ({ page, context }) => {
    await addBottles(page, 2);
    const stash = await context.newPage();
    await stash.goto('/shelf');
    const other = await context.newPage();
    await other.goto(page.url());
    // The one the stash would open: they were added together, so the oldest is last here.
    await other
        .getByRole('link', { name: /^Change or remove/ })
        .last()
        .click();
    await other.getByTestId('remove-bottle').click();
    await other.getByTestId('remove-bottle-confirm').click();
    await expect(other.getByTestId('status')).toContainText('The bottle is removed');

    await page
        .getByTestId('bottle')
        .last()
        .getByRole('button', { name: /^Open this/ })
        .click();
    await expectGoneOnBourbonPage(page);
    await expect(page.getByTestId('bottle')).toHaveCount(1);

    await stash.getByRole('button', { name: `Open one: ${NAME}` }).click();
    await expect(stash.getByTestId('status')).toHaveText(GONE);
    await expect(stash.getByTestId('bottle-counts')).toHaveText('1 sealed');
    await stash.getByRole('button', { name: `Open: ${NAME}` }).click();
    await expect(stash.getByTestId('status')).toHaveText(`${NAME} opened.`);
});

test('story 3.4 regression: removing or saving a tasting that was removed in another tab', async ({
    page,
    context,
}) => {
    await rate(page, 4, '2026-02-01');
    const editing = await context.newPage();
    await editing.goto(page.url());
    await editing.getByRole('link', { name: /^Edit the tasting/ }).click();
    await expect(editing.getByTestId('tasting-form')).toBeVisible();
    const other = await context.newPage();
    await other.goto(page.url());
    const remove = async (tab: Page) => {
        await tab.getByRole('button', { name: /^Remove the tasting/ }).click();
        await tab.getByTestId('remove-tasting-confirm').click();
    };
    await remove(other);
    await expect(other.getByTestId('status')).toHaveText('Tasting removed.');

    await remove(page);
    await expectGoneOnBourbonPage(page);
    await expect(page.getByRole('alertdialog')).toBeHidden();
    await expect(page.getByTestId('tasting')).toHaveCount(0);

    await editing.getByTestId('tasting-submit').click();
    await expectGoneOnBourbonPage(editing);
});
