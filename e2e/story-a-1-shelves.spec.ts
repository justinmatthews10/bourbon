import { expect, test, type Page } from '@playwright/test';

import { collectConsoleErrors, expectAccessible, expectNoSidewaysScroll, logIn } from './support';

/** The number in the page address of a seeded bourbon. */
async function idOf(page: Page, name: string) {
    await page.goto(`/catalog?q=${encodeURIComponent(name)}`);
    const link = page.getByRole('main').locator('a[href^="/catalog/"]').filter({ hasText: name }).first();
    return (await link.getAttribute('href'))!.split('/').pop()!;
}

// The demo account has a bottle of this one's "Batch A124" (database/seeders/stash.rs).
test("story A.1: a release that's on someone's shelf can't be removed", async ({ page }) => {
    const errors = collectConsoleErrors(page);
    await page.setViewportSize({ width: 320, height: 700 });
    await logIn(page, 'admin@example.test');
    await page.goto(`/admin/catalog/${await idOf(page, 'Lantern Moth Barrel Proof')}`);

    const used = page.getByTestId('release').filter({ has: page.getByTestId('release-in-use') });
    await expect(used).toHaveCount(1);
    await expect(used.getByLabel('What the label says')).toHaveValue('Batch A124');
    await expect(used).toContainText("This release is on someone's shelf, so it can't be removed.");
    await expect(used.getByRole('button')).toHaveCount(0);
    await expect(page.getByRole('button', { name: /^Remove release/ })).toHaveCount(3);
    await expectNoSidewaysScroll(page);
    await expectAccessible(page, errors);
});

test('story A.1: the merge page says how many people have the bourbon', async ({ page }) => {
    const errors = collectConsoleErrors(page);
    await page.setViewportSize({ width: 320, height: 700 });
    await logIn(page, 'admin@example.test');
    const wanted = await idOf(page, 'Marble Goose Last Winter');
    // No other test puts this one on a shelf.
    const nobodys = await idOf(page, 'Hollow Drum');

    await page.goto(`/admin/catalog/${wanted}/merge/${nobodys}`);
    await expect(page.getByTestId('merge-people')).toHaveText(
        'One person has Marble Goose Last Winter on their shelf. It becomes Hollow Drum there, and their bottles and ratings move along.',
    );
    await expect(page.getByRole('main')).not.toContainText('Demo User');
    await expectNoSidewaysScroll(page);
    await expectAccessible(page, errors);

    await page.goto(`/admin/catalog/${nobodys}/merge/${wanted}`);
    await expect(page.getByTestId('merge-people')).toHaveText('Nobody has Hollow Drum on their shelf.');
});
