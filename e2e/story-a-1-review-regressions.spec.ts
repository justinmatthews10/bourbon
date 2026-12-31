import { randomUUID } from 'node:crypto';
import { expect, test, type Page } from '@playwright/test';

import { expectNoSidewaysScroll, importDrafts, logIn, openEntry } from './support';

async function approve(page: Page, name: string) {
    await openEntry(page, name);
    await page.getByLabel('How hard it is to find').first().selectOption('wide');
    await page.getByTestId('approve').click();
    await expect(page.getByTestId('status')).toContainText('is approved');
}

test('story A.1 regression: the merge page shows the proof that goes with a dropped release', async ({ page }) => {
    const id = randomUUID().slice(0, 8);
    const [kept, other] = [`Zslate Barn ${id}`, `Zslate Mill ${id}`];
    importDrafts([
        { name: kept, brand: kept, releases: [{ kind: 'batch', label: 'B-1' }] },
        { name: other, brand: other, releases: [{ kind: 'batch', label: 'B-1', proof: 118.2 }] },
    ]);
    await logIn(page, 'admin@example.test');
    await approve(page, kept);
    await openEntry(page, other);
    await page.getByRole('link', { name: 'Merge it into another whiskey' }).click();
    await page.getByRole('searchbox').fill(kept);
    await page.getByRole('button', { name: 'Search' }).click();
    await page.getByRole('link', { name: kept, exact: true }).click();
    await expect(page.getByTestId('merge-plan')).toContainText('B-1 (batch)');
    await expect(page.getByTestId('merge-plan')).toContainText('118.2');
});

test('story A.1 regression: the message after approving a long name fits the phone', async ({ page }) => {
    const name = `Zlong${'w'.repeat(45)}${randomUUID().slice(0, 8)}`;
    importDrafts([{ name, brand: name }]);
    await logIn(page, 'admin@example.test');
    await approve(page, name);
    await expectNoSidewaysScroll(page);
});

test('story A.1 regression: searching on the merge page with the keyboard keeps focus', async ({ page }) => {
    const name = `Zfocus ${randomUUID().slice(0, 8)}`;
    importDrafts([{ name, brand: name }]);
    await logIn(page, 'admin@example.test');
    await openEntry(page, name);
    await page.getByRole('link', { name: 'Merge it into another whiskey' }).click();
    await page.getByRole('searchbox').fill('paper heron');
    await page.getByRole('searchbox').press('Enter');
    await expect(page.getByRole('link', { name: 'Paper Heron', exact: true })).toBeVisible();
    await expect(page.getByRole('searchbox')).toBeFocused();
});

test('story A.1 regression: the same message twice in a row takes focus both times', async ({ page }) => {
    const name = `Zecho ${randomUUID().slice(0, 8)}`;
    importDrafts([{ name, brand: name }]);
    await logIn(page, 'admin@example.test');
    await openEntry(page, name);
    for (const description of ['Made up.', 'Made up again.']) {
        await page.getByLabel('Description').fill(description);
        await page.getByTestId('save').click();
        await expect(page.getByTestId('status')).toHaveText('Your changes are saved.');
        await expect(page.getByTestId('status')).toBeFocused();
    }
});

test('story A.1 regression: after a refused approval, the field to change is on the screen', async ({ page }) => {
    const name = `Zstyle Barn ${randomUUID().slice(0, 8)}`;
    importDrafts([{ name, brand: name }]);
    await page.setViewportSize({ width: 375, height: 667 });
    await logIn(page, 'admin@example.test');
    await openEntry(page, name);
    // The message is below all the styles, so it doesn't fit on a phone together with the first one.
    for (const style of ['bourbon', 'rye_whiskey']) await page.locator(`#style-${style}`).check();
    await page.getByLabel('How hard it is to find').first().selectOption('wide');
    await page.getByTestId('approve').click();
    await expect(page.getByTestId('styles-error')).not.toBeEmpty();
    await expect(page.locator('[aria-invalid=true]').first()).toBeFocused();
    await expect(page.locator(':focus')).toBeInViewport({ ratio: 1 });
});
