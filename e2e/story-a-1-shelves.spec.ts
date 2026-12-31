import { expect, test, type Page } from '@playwright/test';

import { another, sql } from './friends-support';
import { putOnShelf } from './friend-shelves';
import { collectConsoleErrors, expectAccessible, expectNoSidewaysScroll, logIn } from './support';

/** The number in the page address of a seeded bourbon. */
async function idOf(page: Page, name: string) {
    await page.goto(`/catalog?q=${encodeURIComponent(name)}`);
    const link = page.getByRole('main').locator('a[href^="/catalog/"]').filter({ hasText: name }).first();
    return (await link.getAttribute('href'))!.split('/').pop()!;
}

// The demo account has a bottle of this one's "Batch A124" (database/seeders/stash.rs).
test("story A.1: a release that's in someone's stash can't be removed", async ({ page }) => {
    const errors = collectConsoleErrors(page);
    await page.setViewportSize({ width: 320, height: 700 });
    await logIn(page, 'admin@example.test');
    await page.goto(`/admin/catalog/${await idOf(page, 'Lantern Moth Barrel Proof')}`);

    const used = page.getByTestId('release').filter({ has: page.getByTestId('release-in-use') });
    await expect(used).toHaveCount(1);
    await expect(used.getByLabel('What the label says')).toHaveValue('Batch A124');
    await expect(used).toContainText("This release is in someone's stash, so it can't be removed.");
    await expect(used.getByRole('button')).toHaveCount(0);
    await expect(page.getByRole('button', { name: /^Remove release/ })).toHaveCount(3);
    await expectNoSidewaysScroll(page);
    await expectAccessible(page, errors);
});

test('story A.1: the merge page says how many people have the bourbon', async ({ page, browser }) => {
    const errors = collectConsoleErrors(page);
    await page.setViewportSize({ width: 320, height: 700 });
    // Two bourbons of its own, so no other test can put them on a shelf.
    const [wantedName, nobodysName] = ['Wanted', 'Nobody’s'].map((name) => `${name} ${crypto.randomUUID()}`);
    const [wanted, nobodys] = [wantedName, nobodysName].map((name) =>
        sql(
            `insert into products (name, brand, distillery_name, styles, proof, availability, status, created_at, updated_at)
            values (:'name', 'Zz Shelf Test', 'Zz Shelf Test', '["bourbon"]', 90, 'wide', 'approved', now(), now())
            returning id`,
            { name },
        ),
    );
    const someone = await another(browser);
    putOnShelf(someone.email, { [wantedName]: { state: 'owned' } });
    await someone.page.context().close();
    await logIn(page, 'admin@example.test');

    await page.goto(`/admin/catalog/${wanted}/merge/${nobodys}`);
    await expect(page.getByTestId('merge-people')).toHaveText(
        `One person has ${wantedName} in their stash. It becomes ${nobodysName} there, and their bottles and ratings move along.`,
    );
    await expect(page.getByRole('main')).not.toContainText(someone.name);
    await expectNoSidewaysScroll(page);
    await expectAccessible(page, errors);

    await page.goto(`/admin/catalog/${nobodys}/merge/${wanted}`);
    await expect(page.getByTestId('merge-people')).toHaveText(`Nobody has ${nobodysName} in their stash.`);
});
