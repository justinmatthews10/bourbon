import { expect, test, type Page } from '@playwright/test';

import { openDemoStats } from './analytics-support';
import {
    addBottles,
    collectConsoleErrors,
    expectAccessible,
    expectNoSidewaysScroll,
    openBourbon,
    signUpNew,
} from './support';

// Not `part`: the line above each chart is called "summary" too.
const tiles = (page: Page) => page.getByRole('region', { name: 'Your collection' });

test('story_7_1: what is on the shelf and what it cost', async ({ page }) => {
    const errors = collectConsoleErrors(page);
    await openDemoStats(page);
    const paid = tiles(page).getByTestId('paid');
    await expect(paid.getByRole('term')).toHaveText("Paid for what's on your shelf");
    await expect(paid.getByTestId('figure')).toHaveText('$360');
    await expect(paid.getByTestId('note')).toHaveText('Not counted: 2 bottles without a price.');

    await expect(tiles(page).getByTestId('bottles').getByTestId('figure')).toHaveText('5 Sealed5 Open7 Finished');

    const perPour = tiles(page).getByTestId('per-pour');
    await expect(perPour.getByRole('term')).toHaveText('Average cost per pour of your open bottles');
    await expect(perPour.getByTestId('figure')).toHaveText('$2.55');
    await expect(perPour).toContainText('A pour is 1.5 oz.');
    await expect(perPour.getByTestId('note')).toHaveText('Not counted: 1 open bottle without a price.');

    for (const colorScheme of ['light', 'dark'] as const) {
        await page.emulateMedia({ colorScheme });
        await expectAccessible(page, errors);
    }
    await page.setViewportSize({ width: 320, height: 640 });
    await expectNoSidewaysScroll(page);
});

test('story_7_1: without a price it says so in words, never $0', async ({ page }) => {
    await signUpNew(page);
    await openBourbon(page, 'Hollow Drum');
    await addBottles(page);
    await page.goto('/analytics');

    const paid = tiles(page).getByTestId('paid');
    await expect(paid.getByTestId('figure')).toHaveText('No prices yet');
    await expect(paid.getByTestId('note')).toHaveText('Not counted: 1 bottle without a price.');
    const perPour = tiles(page).getByTestId('per-pour');
    await expect(perPour.getByTestId('figure')).toHaveText('No open bottles now');
    await expect(perPour.getByTestId('note')).toHaveCount(0);
    await expect(tiles(page)).not.toContainText('$');
    await expect(tiles(page).getByRole('link')).toHaveCount(0);
});
