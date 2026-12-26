import { randomUUID } from 'node:crypto';
import { expect, test, type Page } from '@playwright/test';

import { collectConsoleErrors, expectAccessible, expectNoSidewaysScroll, importDrafts, logIn } from './support';

/** Opens the newest entry with this name. The list is oldest first, and other tests add to it. */
async function openEntry(page: Page, name: string) {
    await page.goto('/admin/catalog');
    const entry = page.getByRole('link', { name, exact: true });
    // An entry can be on a later page, once enough tests have added theirs.
    while (!(await entry.isVisible())) {
        const next = page.getByRole('link', { name: 'Next', exact: true });
        const address = await next.getAttribute('href');
        await next.click();
        await page.waitForURL(`**${address}`);
    }
    await entry.click();
    await expect(page.getByRole('heading', { level: 1 })).toHaveText(name);
}

const status = (page: Page) => page.getByTestId('status');

/** The import refuses a draft of a bourbon that's already there, so the match appears with an edit. */
async function makeDuplicateOf(page: Page, name: string, brand: string) {
    await expect(page.getByTestId('duplicates')).toHaveCount(0);
    await page.getByLabel('Brand', { exact: true }).fill(brand);
    await page.getByLabel('Other names').fill(name);
    await page.getByTestId('save').click();
    await expect(page.getByTestId('duplicates')).toContainText(name);
}

test('story A.1: fix a draft, approve it, then merge its duplicate into it', async ({ page }) => {
    const errors = collectConsoleErrors(page);
    const id = randomUUID().slice(0, 8);
    const brand = `Zinc Lantern ${id}`;
    const [name, other] = [`Zinc Lantern Bonded ${id}`, `Zinc Lantern BiB ${id}`];
    importDrafts([
        { name, brand, releases: [{ kind: 'year', label: '2024' }] },
        {
            name: other,
            brand: other,
            releases: [
                { kind: 'year', label: '2024' },
                { kind: 'pick', label: 'Barrel 7', proof: 101 },
            ],
        },
    ]);
    await logIn(page, 'admin@example.test');

    await test.step('mistakes are shown next to their field', async () => {
        await openEntry(page, name);
        await page.getByLabel('Bottled-in-bond').click();
        await page.getByTestId('approve').click();
        await expect(page.getByTestId('proof-error')).toHaveText('Bottled-in-bond is exactly 100 proof.');
        await expect(page.getByTestId('availability-error')).toHaveText('Choose how hard it is to find.');
        await expect(page.getByLabel('Proof', { exact: true })).toBeFocused();
        await expect(page.getByLabel('Bottled-in-bond')).toBeChecked();
    });

    await test.step('Enter saves and never approves', async () => {
        await page.getByLabel('Bottled-in-bond').click();
        await page.getByLabel('Proof', { exact: true }).fill('95.5');
        await page.getByLabel('Proof', { exact: true }).press('Enter');
        await expect(status(page)).toHaveText('Your changes are saved.');
        await expect(page.getByTestId('entry-status')).toHaveText('Waiting for review');
    });

    await test.step('add and remove releases, then approve', async () => {
        await page.getByTestId('add-release').click();
        await page.getByTestId('add-release').click();
        await expect(page.getByTestId('release')).toHaveCount(3);
        await page.getByTestId('release').nth(2).getByLabel('What the label says').fill('Batch 2');
        await page.getByRole('button', { name: 'Remove release 2' }).click();
        await expect(page.getByTestId('add-release')).toBeFocused();
        await page.getByLabel('How hard it is to find').first().selectOption('limited');
        await page.getByTestId('approve').click();
        await expect(status(page)).toHaveText(`“${name}” is approved. Everyone can see it now.`);
        await expect(page).toHaveURL(/\/admin\/catalog$/);
    });

    await test.step('merge the other one into it', async () => {
        await openEntry(page, other);
        await makeDuplicateOf(page, name, brand);
        await page.getByTestId('merge-link').click();
        // The page before has a link with the same name.
        await page.waitForURL(/\/merge$/);
        await page.getByRole('link', { name, exact: true }).click();
        await expect(page.getByTestId('merge-from')).toContainText(other);
        await expect(page.getByTestId('merge-kept')).toContainText(name);
        await expect(page.getByTestId('merge-plan')).toContainText('Barrel 7 (store or barrel pick)');
        await expect(page.getByText("This can't be undone.")).toBeVisible();
        await page.getByTestId('merge').click();
        await expect(status(page)).toHaveText(`“${other}” is merged into “${name}”.`);
        await expect(page.getByLabel('Other names')).toHaveValue(other);
        // 2024, Batch 2 and Barrel 7. The second 2024 is dropped.
        await expect(page.getByTestId('release')).toHaveCount(3);
        await expect(page.getByTestId('approve')).toHaveCount(0);
        await expect(page.getByTestId('reject-form')).toHaveCount(0);
    });
    expect(errors).toEqual([]);
});

test('story A.1: reject with a reason, and an old tab changes nothing', async ({ page, context }) => {
    const name = `Zinc Kettle ${randomUUID().slice(0, 8)}`;
    importDrafts([{ name, brand: name }]);
    await logIn(page, 'admin@example.test');
    await openEntry(page, name);
    const oldTab = await context.newPage();
    await oldTab.goto(page.url());

    const reason = page.getByLabel('Reason for rejecting it');
    await reason.fill('We already have this one.');
    await page.getByTestId('reject').click();
    await expect(status(page)).toHaveText(`“${name}” is rejected.`);

    await oldTab.getByLabel('Name', { exact: true }).fill('Old news');
    await oldTab.getByTestId('approve').click();
    await expect(status(oldTab)).toHaveText(/changed after you opened it, so nothing was saved/);
    await expect(oldTab.getByLabel('Name', { exact: true })).toHaveValue(name);
    await expect(oldTab.getByTestId('entry-status')).toHaveText('Rejected');
    await expect(oldTab.getByLabel('Reason for rejecting it')).toHaveValue('We already have this one.');
});

test('story A.1: every page is accessible and fits a small phone', async ({ page }) => {
    // Fourteen full accessibility checks.
    test.slow();
    const errors = collectConsoleErrors(page);
    const id = randomUUID().slice(0, 8);
    const brand = `Zinc Harbor ${id}`;
    // One long word, the hardest thing to fit.
    const [kept, other] = [`Zincharbor${'long'.repeat(15)}${id}`, `Zinc Harbor ${id}`];
    importDrafts([
        { name: kept, brand },
        { name: other, brand: other, releases: [{ kind: 'batch', label: 'Batch 1', proof: 85 }] },
    ]);
    await logIn(page, 'admin@example.test');
    await openEntry(page, kept);
    await page.getByLabel('How hard it is to find').selectOption('wide');
    await page.getByTestId('approve').click();
    await expect(status(page)).toContainText('is approved');
    await openEntry(page, other);
    await makeDuplicateOf(page, kept, brand);
    const entry = new URL(page.url()).pathname;
    await page.getByRole('link', { name: 'Merge into this one' }).click();
    await expect(page.getByTestId('merge')).toBeVisible();
    const confirm = new URL(page.url()).pathname;

    for (const colorScheme of ['light', 'dark'] as const) {
        await page.emulateMedia({ colorScheme });
        for (const address of [
            '/admin',
            '/admin/catalog',
            '/admin/catalog?tab=rejected',
            entry,
            `${entry}/merge`,
            `${entry}/merge?q=nothing-like-this`,
            confirm,
        ]) {
            await test.step(`${colorScheme} ${address}`, async () => {
                await page.goto(address);
                await expectAccessible(page, errors);
            });
        }
    }

    await page.goto(entry);
    await page.getByText('Show it as it was before any edits').click();
    await expect(page.getByTestId('proposed')).toContainText('batch, label Batch 1, proof 85');
    await expect(page.getByTestId('sources').getByRole('link')).toHaveAttribute('rel', 'noreferrer noopener');
    await page.getByLabel('Proof', { exact: true }).fill('');
    await page.getByLabel('Bourbon', { exact: true }).click();
    await page.getByTestId('approve').click();
    await expect(page.getByTestId('proof-error')).toContainText('Enter a number');
    await expectAccessible(page, errors);

    await page.setViewportSize({ width: 320, height: 640 });
    for (const address of ['/admin/catalog', entry, `${entry}/merge`, confirm]) {
        await page.goto(address);
        await expectNoSidewaysScroll(page);
    }
});

test('story A.1 regression: a failed save and the field to fix can both be seen on a phone', async ({
    page,
    context,
}) => {
    const name = `Zinc Compass ${randomUUID().slice(0, 8)}`;
    importDrafts([{ name, brand: name }]);
    await logIn(page, 'admin@example.test');
    await openEntry(page, name);

    await context.setOffline(true);
    await page.getByTestId('save').click();
    await expect(page.getByTestId('request-problem')).toContainText('Check your connection');
    await expect(page.getByTestId('request-problem')).toBeInViewport({ ratio: 1 });
    await expect(page.getByTestId('save')).toBeInViewport();
    await context.setOffline(false);

    // The field with the mistake gets the same clear focus ring as any other field.
    const ring = (label: string) => page.getByLabel(label).evaluate((field) => getComputedStyle(field).boxShadow);
    await page.getByLabel('Price range').focus();
    const normal = await ring('Price range');
    await page.getByTestId('approve').click();
    await expect(page.getByLabel('How hard it is to find')).toBeFocused();
    expect(await ring('How hard it is to find')).toBe(normal);
});
