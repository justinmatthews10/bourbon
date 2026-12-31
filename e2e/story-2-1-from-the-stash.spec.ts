import { expect, test } from '@playwright/test';

import { addBottles, collectConsoleErrors, expectAccessible, openBourbon, signUpNew } from './support';

const NAME = 'Salt Owl High Rye';

test('story 2.1: "Add bottle" in the stash says to find the whiskey first, and keeps that in mind', async ({
    page,
}) => {
    const errors = collectConsoleErrors(page);
    await signUpNew(page);
    await openBourbon(page, 'Paper Heron');
    await addBottles(page);
    await page.goto('/shelf');
    await page.getByRole('link', { name: 'Add bottle', exact: true }).click();

    await expect(page.getByRole('heading', { level: 1, name: 'Add a bottle' })).toBeVisible();
    await expect(page.getByText('Find your whiskey first, then tap Add.')).toBeVisible();
    await expectAccessible(page, errors);
    await page.getByRole('link', { name: 'Next', exact: true }).click();
    await expect(page).toHaveURL(/page=2/);
    await expect(page.getByRole('heading', { level: 1, name: 'Add a bottle' })).toBeVisible();
    await page.getByRole('searchbox').fill('salt owl high');
    await expect(page.getByTestId('result')).toHaveCount(1);
    await expect(page.getByRole('heading', { level: 1, name: 'Add a bottle' })).toBeVisible();

    await page.getByRole('link', { name: `Add ${NAME}` }).click();
    await expect(page.getByRole('radio', { name: 'Owned' })).toBeChecked();
    await page.getByTestId('add-submit').click();
    await expect(page.getByTestId('added')).toContainText(`Added ${NAME} to your stash.`);
});

test('story 2.1: an empty wishlist leads to the catalog for a wish', async ({ page }) => {
    await signUpNew(page);
    await page.goto('/shelf?tab=wishlist');
    await page.getByRole('link', { name: 'Add to wishlist' }).click();
    await expect(page.getByRole('heading', { level: 1, name: 'Add to your wishlist' })).toBeVisible();
    await page.getByRole('searchbox').fill('salt owl');
    await page.getByRole('link', { name: `Add ${NAME}` }).click();
    await expect(page.getByRole('radio', { name: 'Wishlist' })).toBeChecked();
});

test('story 2.1: looking for a wish, nothing adds a bottle by mistake', async ({ page }) => {
    await signUpNew(page);
    await openBourbon(page, NAME);
    await addBottles(page);
    await page.goto('/catalog?add=wishlist&q=salt+owl');
    const row = page.getByRole('listitem').filter({ hasText: NAME });
    await expect(row).toContainText('Owned · 1 sealed');
    // It can't go on the wishlist while they own it, and the form would add another bottle.
    await expect(row.getByRole('link', { name: `Add ${NAME}` })).toHaveCount(0);
    await expect(page.getByRole('link', { name: 'Add Salt Owl', exact: true })).toBeVisible();
});

test('story 1.2: on a phone, the bottles start in the upper half of the stash', async ({ page }) => {
    await page.setViewportSize({ width: 375, height: 812 });
    await signUpNew(page);
    await openBourbon(page, NAME);
    await addBottles(page);
    await page.goto('/shelf');
    const { y } = (await page.getByTestId('shelf-row').first().boundingBox())!;
    expect(y).toBeLessThan(330);
});
