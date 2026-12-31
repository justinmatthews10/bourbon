import { expect, type Page } from '@playwright/test';

/** Opens the three dots beside someone's name and chooses Remove or Block. The question is open after it. */
export async function choose(page: Page, choice: 'Remove friend' | 'Block', name = 'Sam Taster') {
    await page.getByRole('button', { name: `More about ${name}` }).click();
    await page
        .getByRole('dialog', { name })
        .getByRole('button', { name: new RegExp(`^${choice}`) })
        .click();
    await expect(page.getByRole('alertdialog')).toBeVisible();
}

/** Goes from a friend's card to a page about them. The menu is on top of each of those. */
export async function openFriend(page: Page, name = 'Sam Taster') {
    await page.goto('/friends');
    await page.getByTestId('friend').getByRole('link', { name }).click();
    await expect(page).toHaveURL(/\/friends\/\d+$/);
    await page.goto(`${page.url()}/together`);
    await expect(page.getByRole('heading', { level: 1, name })).toBeVisible();
}
