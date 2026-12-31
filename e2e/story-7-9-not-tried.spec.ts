import { expect, test } from '@playwright/test';

import { openDemoStats, part } from './analytics-support';
import {
    addBottles,
    collectConsoleErrors,
    expectAccessible,
    expectNoSidewaysScroll,
    openBourbon,
    rate,
    signUpNew,
} from './support';

test('story_7_9: all rated', async ({ page }) => {
    await openDemoStats(page);
    await expect(part(page, 'not-tried').getByTestId('empty')).toHaveText("You've rated every whiskey in your stash.");
});

test('story_7_9: what is on the shelf and not rated, open ones first', async ({ page }) => {
    const errors = collectConsoleErrors(page);
    await signUpNew(page);
    const card = part(page, 'not-tried');
    const summary = card.getByTestId('summary-line');
    await openBourbon(page, 'Ninth Fence Toasted Gate');
    await addBottles(page);
    await page.goto('/analytics');
    await expect(summary).toHaveText("The one whiskey in your stash isn't rated yet.");

    await openBourbon(page, 'Tin Rooster');
    await addBottles(page);
    await page.getByRole('button', { name: /^Open this/ }).click();
    await expect(page.getByTestId('status')).toContainText('opened');
    await page.goto('/analytics');
    await expect(summary).toHaveText("2 of your 2 whiskeys aren't rated yet.");
    const rows = card.getByTestId('whiskey');
    await expect(rows.getByRole('link')).toHaveText([/Tin Rooster/, 'Ninth Fence Toasted Gate']);
    // The brand, as in the stash.
    await expect(rows.nth(1).getByText('Ninth Fence', { exact: true })).toBeVisible();
    await expect(rows.first().getByTestId('open')).toHaveText('Open');
    await expect(rows.nth(1).getByTestId('open')).toHaveCount(0);
    for (const colorScheme of ['light', 'dark'] as const) {
        await page.emulateMedia({ colorScheme });
        await expectAccessible(page, errors);
    }
    await page.setViewportSize({ width: 320, height: 640 });
    await expectNoSidewaysScroll(page);

    await rows.first().getByRole('link').click();
    await rate(page, 3);
    await page.goto('/analytics');
    await expect(summary).toHaveText("1 of your 2 whiskeys isn't rated yet.");
});
