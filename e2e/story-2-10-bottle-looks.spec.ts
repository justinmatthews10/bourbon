import { readdirSync, readFileSync } from 'node:fs';

import { expect, test } from '@playwright/test';

import { americanAToG } from '../resources/js/lib/bottles/american-a-g';
import { americanHToO } from '../resources/js/lib/bottles/american-h-o';
import { americanOToZ } from '../resources/js/lib/bottles/american-o-z';
import { lookFor } from '../resources/js/lib/bottles/looks';
import { scotch } from '../resources/js/lib/bottles/scotch';
import { world } from '../resources/js/lib/bottles/world';
import { sql } from './friends-support';
import {
    addBottles,
    collectConsoleErrors,
    expectAccessible,
    expectNoSidewaysScroll,
    openBourbon,
    signUpNew,
} from './support';

const NAME = "Maker's Mark Made-Up Finish";
const TURKEY = 'Turkey Tom';
const UNKNOWN = 'Lantern Moth Barrel Proof';
const DRAFTS = 'data/seed/catalog-drafts';

/** One for all of these tests, because the catalog's own tests count its pages. */
test.beforeAll(() => {
    sql(
        `begin;
        select pg_advisory_xact_lock(8);
        insert into products (name, brand, distillery_name, styles, proof, status, availability, created_at, updated_at)
        select :'name', 'Maker''s Mark', 'Made-Up Hollow', '["wheated"]', 90, 'approved', 'allocated', now(), now()
        where not exists (select 1 from products where name = :'name');
        insert into products (name, brand, distillery_name, styles, proof, status, availability, created_at, updated_at)
        select :'turkey', :'turkey', 'Made-Up Hollow', '["bourbon"]', 90, 'approved', 'allocated', now(), now()
        where not exists (select 1 from products where name = :'turkey');
        commit;`,
        { name: NAME, turkey: TURKEY },
    );
});

test('story 2.10: a known brand has its own bottle in the search, on its page and in the grid', async ({ page }) => {
    const errors = collectConsoleErrors(page);
    const drawn = page.locator('[data-look="square"]').filter({ visible: true });
    await signUpNew(page);
    await page.goto(`/catalog?q=${encodeURIComponent(NAME)}`);
    await expect(page.getByTestId('result').locator('[data-look="square"]')).toBeVisible();

    await openBourbon(page, NAME);
    await expect(drawn).toHaveCount(1);
    await expect(page.getByText("Our drawing, not the brand's.")).toBeVisible();
    await expectNoSidewaysScroll(page);

    await addBottles(page);
    await page.goto('/shelf');
    await page.getByRole('button', { name: 'Grid', exact: true }).click();
    await expect(page.getByTestId('slot').locator('[data-look="square"]')).toBeVisible();
    for (const colorScheme of ['light', 'dark'] as const) {
        await page.emulateMedia({ colorScheme });
        await expectAccessible(page, errors);
    }
});

test('story 2.10: a bottle made in the shape of something is drawn as that', async ({ page }) => {
    const errors = collectConsoleErrors(page);
    await signUpNew(page);
    await page.goto(`/catalog?q=${encodeURIComponent(TURKEY)}`);
    await expect(page.getByTestId('result').locator('[data-look="turkey"]')).toBeVisible();

    await openBourbon(page, TURKEY);
    await expect(page.locator('[data-look="turkey"]').filter({ visible: true })).toHaveCount(1);
    await expectNoSidewaysScroll(page);
    for (const colorScheme of ['light', 'dark'] as const) {
        await page.emulateMedia({ colorScheme });
        await expectAccessible(page, errors);
    }
});

test('story 2.10: no two legendary whiskeys look the same', () => {
    const approved = JSON.parse(readFileSync('data/seed/catalog-approved.json', 'utf8')) as Record<string, string>;
    const legendary = Object.keys(approved)
        .filter((file) => approved[file] === 'discontinued')
        .map((file) => JSON.parse(readFileSync(`${DRAFTS}/${file}`, 'utf8')) as { name: string; brand: string });
    const looks = new Set(legendary.map((whiskey) => JSON.stringify(lookFor(whiskey))));

    expect(legendary.length).toBeGreaterThan(0);
    expect(looks.size).toBe(legendary.length);
});

test('story 2.10: a brand nobody has drawn keeps the plain bottle', async ({ page }) => {
    await signUpNew(page);
    await openBourbon(page, UNKNOWN);
    await expect(page.getByTestId('bottle-illustration').filter({ visible: true })).toHaveCount(1);
    await expect(page.locator('[data-look]')).toHaveCount(0);
});

test('story 2.10: every whiskey in the catalog has a look, and every look a whiskey', () => {
    const drafts = readdirSync(DRAFTS)
        .filter((file) => file.endsWith('.json'))
        .map((file) => JSON.parse(readFileSync(`${DRAFTS}/${file}`, 'utf8')) as { name: string; brand: string });
    const known = new Set(drafts.flatMap(({ name, brand }) => [brand, `${brand}: ${name}`]));
    const groups = [americanAToG, americanHToO, americanOToZ, scotch, world];
    const drawn = groups.flatMap((looks) =>
        Object.entries(looks).flatMap(([brand, [, others]]) => [
            brand,
            ...Object.keys(others ?? {}).map((name) => `${brand}: ${name}`),
        ]),
    );

    expect(drafts.filter(({ brand }) => !drawn.includes(brand))).toEqual([]);
    expect(drawn.filter((look) => !known.has(look))).toEqual([]);
    expect(new Set(drawn).size).toBe(drawn.length);
});
