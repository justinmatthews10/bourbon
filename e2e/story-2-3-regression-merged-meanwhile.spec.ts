import { randomUUID } from 'node:crypto';
import { expect, test } from '@playwright/test';

import { addBottles, bourbonId, mergeElsewhere, openBourbon, rate, signUpNew, suggest } from './support';

const KEPT = 'Velvet Plough Bonded';

test('story 2.3 regression: a bottle of a bourbon merged meanwhile is not dropped without a word', async ({ page }) => {
    await signUpNew(page);
    await openBourbon(page, KEPT);
    const kept = bourbonId(page);
    await suggest(page, `Plover ${randomUUID().slice(0, 8)}`);
    const gone = bourbonId(page);
    await page.getByRole('link', { name: 'Add bottle' }).click();
    await page.getByRole('button', { name: /^Add price/ }).click();
    await page.getByLabel('Price you paid, in dollars').fill('64.99');
    await page.getByLabel('Store').fill('Corner Shop');
    await mergeElsewhere(page, gone, kept);

    await page.getByTestId('add-submit').click();
    await expect(page.getByTestId('form-error')).toContainText("your bottle wasn't saved");
    await expect(page.getByTestId('form-error')).toBeFocused();
    await expect(page.getByRole('heading', { level: 1 })).toHaveText(`Add ${KEPT}`);
    await expect(page.getByLabel('Price you paid, in dollars')).toHaveValue('64.99');

    await page.getByTestId('add-submit').click();
    await expect(page.getByRole('heading', { level: 1 })).toHaveText(KEPT);
    await expect(page.getByTestId('bottle')).toContainText('$64.99 · Corner Shop');
});

test('story 2.4 regression: a shelf button of a bourbon merged meanwhile says nothing was changed', async ({
    page,
}) => {
    await signUpNew(page);
    await openBourbon(page, KEPT);
    const kept = bourbonId(page);
    await addBottles(page);
    await suggest(page, `Plover ${randomUUID().slice(0, 8)}`);
    await mergeElsewhere(page, bourbonId(page), kept);

    await page.getByRole('button', { name: 'Add to wishlist' }).click();
    await expect(page.getByTestId('status')).toContainText('so nothing was changed');
    await expect(page.getByRole('heading', { level: 1 })).toHaveText(KEPT);
    await expect(page.getByTestId('shelf-state')).toHaveText('Owned · 1 sealed');
});

test('story 3.4 regression: removing a rating of a bourbon merged meanwhile says it is still there', async ({
    page,
}) => {
    await signUpNew(page);
    await openBourbon(page, KEPT);
    const kept = bourbonId(page);
    await suggest(page, `Plover ${randomUUID().slice(0, 8)}`);
    await rate(page, 3, '2026-05-05');
    await mergeElsewhere(page, bourbonId(page), kept);

    await page.getByRole('button', { name: /^Remove the tasting/ }).click();
    await page.getByTestId('remove-tasting-confirm').click();
    await expect(page.getByTestId('status')).toContainText("so it wasn't removed");
    await expect(page.getByTestId('status')).toContainText('This is the one we kept.');
    await expect(page.getByRole('heading', { level: 1 })).toHaveText(KEPT);
    await expect(page.getByTestId('tasting')).toHaveCount(1);
});
