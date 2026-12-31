import { expect, test, type Page } from '@playwright/test';

import { expectTooltipsByKeyboard, expectTooltipsByTouch, markNames } from './analytics-support';
import { putOnShelf, share, withRobin, type OnShelf } from './friend-shelves';
import { collectConsoleErrors, expectAccessible, expectNoSidewaysScroll } from './support';

const card = (page: Page, id: string) => page.getByTestId(id);

const shelf: Record<string, OnShelf> = {
    'Marble Goose 12 Year': { state: 'owned', bottles: [3, 1], stars: 5, flavors: ['Oak', 'Caramel'] },
    'Marble Goose Wheated': { state: 'owned', stars: 4, flavors: ['Caramel'] },
    'Lantern Moth Barrel Proof': { state: 'owned', stars: 3.5, flavors: ['Smoke'] },
    'Sleepy Anvil High Rye': { state: 'tasted' },
    'Crooked Ladder Top Rung': { state: 'wishlist', stars: 5, flavors: ['Honey'] },
};

test('story 8.12: what a friend likes, counted by whiskey', async ({ page, hasTouch }) => {
    const errors = collectConsoleErrors(page);
    const { robin, address } = await withRobin(page);
    putOnShelf(robin, shelf);
    await page.goto(`${address}/together`);
    await page.getByRole('navigation', { name: 'Robin Ashdown' }).getByRole('link', { name: 'Stats' }).click();
    await expect(page.getByRole('heading', { level: 2 })).toHaveText([
        'Flavors they rate highest',
        'Styles',
        'Rarity',
        'Distilleries',
    ]);

    expect(await markNames(card(page, 'flavors'))).toEqual(['Caramel: 2 whiskeys', 'Oak: 1 whiskey']);
    // Equal ones by the name people see.
    expect(await markNames(card(page, 'styles'))).toEqual([
        'Straight bourbon: 4 whiskeys',
        'Wheated: 3 whiskeys',
        'Cask strength: 1 whiskey',
        'High-rye: 1 whiskey',
    ]);
    // Common, Rare and Legendary have none, so they aren't there.
    const rarities = await markNames(card(page, 'rarity'));
    expect(rarities[0]).toBe('Uncommon: 2 whiskeys');
    expect(await markNames(card(page, 'distilleries'))).toEqual([
        'Marble Goose Distilling: 2 whiskeys',
        'Sleepy Anvil Distilling: 1 whiskey',
        'Bought in or undisclosed: 1 whiskey',
    ]);
    await expect(card(page, 'distilleries').getByTestId('note')).toHaveText('Not ranked: bought in or undisclosed.');
    await expect(card(page, 'flavors').getByTestId('note')).toHaveCount(0);
    await expect(page.getByRole('main')).not.toContainText(/bottle|sealed|\$|2026/);

    await expectTooltipsByKeyboard(page, card(page, 'styles'));
    if (hasTouch) await expectTooltipsByTouch(card(page, 'distilleries'));
    for (const colorScheme of ['light', 'dark'] as const) {
        await page.emulateMedia({ colorScheme });
        await expectAccessible(page, errors);
    }
    await page.setViewportSize({ width: 320, height: 640 });
    await expectNoSidewaysScroll(page);
});

test('story 8.12: two whiskeys are too few, and three without good ratings have no flavors', async ({ page }) => {
    const { robin, address } = await withRobin(page);
    putOnShelf(robin, {
        'Tin Rooster': { state: 'owned', bottles: [2, 2] },
        'Hollow Drum': { state: 'tasted', stars: 3.5, flavors: ['Oak'] },
        'Salt Owl': { state: 'wishlist' },
    });
    await page.goto(`${address}/stats`);
    await expect(page.getByTestId('too-little')).toHaveText(
        'Too little to show yet. Stats start once Robin owns or tasted 3 whiskeys.',
    );
    await expect(page.getByRole('heading', { level: 2 })).toHaveCount(0);

    putOnShelf(robin, { 'Velvet Plough': { state: 'tasted' } });
    await page.reload();
    await expect(page.getByTestId('too-little')).toHaveCount(0);
    await expect(card(page, 'flavors').getByTestId('empty')).toHaveText('No flavors on those yet.');
    expect(await markNames(card(page, 'rarity'))).toEqual(['Common: 3 whiskeys']);
});

test('story 8.12: what doesn’t fit is counted', async ({ page }) => {
    const { robin, address } = await withRobin(page);
    const flavors = ['Apple', 'Banana', 'Caramel', 'Cedar', 'Cherry', 'Clove', 'Honey', 'Mint', 'Nuts', 'Oak'];
    const oneOfEach = ['Paper Heron', 'Sleepy Anvil', 'Marble Goose Wheated', 'Ninth Fence', 'Tin Rooster'];
    oneOfEach.push('Fiddler’s Gap', 'Salt Owl', 'Velvet Plough');
    putOnShelf(robin, Object.fromEntries(oneOfEach.map((name) => [name, { state: 'tasted' }])));
    putOnShelf(robin, { 'Hollow Drum': { state: 'tasted', stars: 5, flavors } });
    await page.goto(`${address}/stats`);
    await expect(card(page, 'flavors').getByRole('option')).toHaveCount(8);
    await expect(card(page, 'flavors').getByTestId('note')).toHaveText('And 2 more flavors.');
    await expect(card(page, 'distilleries').getByRole('option')).toHaveCount(8);
    await expect(card(page, 'distilleries').getByTestId('note')).toHaveText('And 1 more distillery.');
});

test('story 8.12: with a private stash the tab is gone, and the address says why', async ({ page }) => {
    const errors = collectConsoleErrors(page);
    const { robin, address } = await withRobin(page);
    putOnShelf(robin, shelf);
    share(robin, false, true);
    await page.goto(`${address}/stats`);
    await expect(page.getByTestId('kept-private')).toHaveText('Robin keeps their stash private.');
    await expect(page.getByRole('navigation', { name: 'Robin Ashdown' }).getByRole('link')).toHaveText([
        'Wishlist',
        'You and Robin',
    ]);
    await expect(page.getByRole('heading', { level: 2 })).toHaveCount(0);
    await expectAccessible(page, errors);
});
