import { expect, test, type Page, type Route } from '@playwright/test';

import { addBottles, openBourbon, signUpNew } from './support';

const choose = (page: Page) => page.getByTestId('photo-file').setInputFiles('tests/fixtures/photos/bottle.jpg');
/** Every answer has a new address for the same file. */
const file = async (page: Page) => (await page.getByTestId('my-photo').getAttribute('src'))!.split('?')[0];

/** As slow as a large photo on a phone. The page then knows when it's done. */
const slowDown = (page: Page) =>
    page.evaluate(() => {
        const real = Reflect.get(HTMLCanvasElement.prototype, 'toBlob') as (...given: unknown[]) => void;
        HTMLCanvasElement.prototype.toBlob = function (this: HTMLCanvasElement, done, ...rest) {
            const ready = (blob: Blob | null) => {
                done(blob);
                setTimeout(() => (document.documentElement.dataset.ready = 'yes'), 300);
            };
            setTimeout(() => Reflect.apply(real, this, [ready, ...rest]), 1500);
        };
    });

const expectReady = (page: Page) => expect(page.locator('html')).toHaveAttribute('data-ready', 'yes');

test.beforeEach(async ({ page }) => {
    await signUpNew(page);
    await openBourbon(page, 'Lantern Moth Barrel');
    await addBottles(page);
    await page.getByRole('link', { name: /^Add a photo of this/ }).click();
    await expect(page.getByRole('heading', { name: 'Your photo' })).toBeVisible();
});

for (const slowPage of [false, true]) {
    const when = slowPage ? 'and the next page is slow' : 'and the next page is there at once';

    test(`story 2.6 regression: leaving while a photo is made ready keeps the old one, ${when}`, async ({ page }) => {
        await choose(page);
        await expect(page.getByTestId('status')).toHaveText('Your photo is saved.');
        const old = await file(page);
        const changes: string[] = [];
        page.on('request', (request) => request.method() !== 'GET' && changes.push(request.url()));
        if (slowPage) {
            const holdBack = async (route: Route) => {
                await expectReady(page);
                await route.continue();
            };
            await page.route(/\/catalog\/\d+$/, holdBack, { times: 1 });
        }

        await slowDown(page);
        await choose(page);
        await expect(page.getByText('Getting your photo ready…')).toBeVisible();
        page.on('dialog', (dialog) => void dialog.accept());
        await page.getByRole('link', { name: /^Back to/ }).click();
        await expectReady(page);
        await expect(page.getByTestId('bottle')).toHaveCount(1);
        expect(changes).toEqual([]);
        await page.reload();
        expect(await file(page)).toBe(old);
    });
}

test('story 2.6 regression: a photo for a bottle that was removed in another tab', async ({ page, context }) => {
    const other = await context.newPage();
    await other.goto(page.url());
    await other.getByTestId('remove-bottle').click();
    await other.getByTestId('remove-bottle-confirm').click();
    await expect(other.getByTestId('status')).toContainText('The bottle is removed');

    const questions: string[] = [];
    page.on('dialog', (dialog) => {
        questions.push(dialog.message());
        void dialog.dismiss();
    });
    await choose(page);
    await expect(page.getByTestId('status')).toHaveText('That was removed already, so nothing was changed.');
    await expect(page.getByRole('heading', { level: 1 })).toContainText('Lantern Moth Barrel');
    expect(questions).toEqual([]);
});
