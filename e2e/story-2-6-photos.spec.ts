import { readFileSync } from 'node:fs';
import { expect, test, type Locator, type Page } from '@playwright/test';

import {
    addBottles,
    collectConsoleErrors,
    expectAccessible,
    expectNoSidewaysScroll,
    openBourbon,
    signUpNew,
} from './support';

const PLACE = '38.0406,-84.5037';
const STORAGE = 'http://127.0.0.1:8333/';
/** 60 by 80, light blue with a bottle, and a red bar along the top. */
const picture = readFileSync('tests/fixtures/photos/bottle.jpg');

/** The picture as a phone held sideways saves it: with a note to turn it, and the place it was taken. */
function phonePhoto() {
    const place = Buffer.from(`${PLACE}\0`);
    const tiff = Buffer.concat([Buffer.from('MM\0*\0\0\0\x08', 'latin1'), Buffer.alloc(30), place]);
    tiff.writeUInt16BE(2, 8);
    // The place, as the picture's description. It starts after these 38 bytes.
    tiff.writeUInt16BE(0x010e, 10);
    tiff.writeUInt16BE(2, 12);
    tiff.writeUInt32BE(place.length, 14);
    tiff.writeUInt32BE(38, 18);
    // "Turn it a quarter to the right."
    tiff.writeUInt16BE(0x0112, 22);
    tiff.writeUInt16BE(3, 24);
    tiff.writeUInt32BE(1, 26);
    tiff.writeUInt16BE(6, 30);
    const exif = Buffer.concat([Buffer.from('Exif\0\0', 'latin1'), tiff]);
    const start = Buffer.from([0xff, 0xe1, 0, 0]);
    start.writeUInt16BE(exif.length + 2, 2);

    return Buffer.concat([picture.subarray(0, 2), start, exif, picture.subarray(2)]);
}

const jpeg = (buffer: Buffer, name = 'bottle.jpg') => ({ name, mimeType: 'image/jpeg', buffer });
const photo = (page: Page | Locator) => page.getByTestId('my-photo');
const choose = (page: Page, file: Parameters<ReturnType<Page['locator']>['setInputFiles']>[0]) =>
    page.getByTestId('photo-file').setInputFiles(file);

async function openBottle(page: Page) {
    await signUpNew(page);
    await openBourbon(page, 'Lantern Moth Barrel');
    await addBottles(page);
    await page.getByRole('link', { name: /^Add a photo of this/ }).click();
    await expect(page.getByRole('heading', { name: 'Your photo' })).toBeInViewport();
}

async function addPhoto(page: Page) {
    await choose(page, jpeg(picture));
    await expect(page.getByTestId('status')).toHaveText('Your photo is saved.');
    await expect(photo(page)).toBeVisible();
}

/** What storage has: the file itself, and how it looks. */
async function stored(page: Page) {
    const url = (await photo(page).getAttribute('src'))!;
    const file = await (await page.request.get(url)).body();
    const look = await photo(page).evaluate(async (shown: HTMLImageElement) => {
        await shown.decode();
        const { naturalWidth: width, naturalHeight: height } = shown;
        // Drawing it from its own address would make the canvas unreadable.
        const image = await createImageBitmap(await (await fetch(shown.src, { cache: 'reload' })).blob());
        const canvas = new OffscreenCanvas(width, height);
        const pen = canvas.getContext('2d')!;
        pen.drawImage(image, 0, 0);
        const isRed = (x: number, y: number) => {
            const [red, green, blue] = pen.getImageData(x, y, 1, 1).data;

            return red! > 150 && green! < 110 && blue! < 110;
        };

        return { width, height, redTop: isRed(width / 2, 4), redRight: isRed(width - 5, height / 2) };
    });

    return { file, look };
}

test('story_2_6_a_sideways_photo_is_upright_and_has_no_place_in_it', async ({ page }) => {
    const errors = collectConsoleErrors(page);
    await openBottle(page);
    const photoWithPlace = phonePhoto();
    expect(photoWithPlace.includes(PLACE)).toBe(true);

    const sending = page.waitForRequest((request) => request.method() === 'PUT' && request.url().startsWith(STORAGE));
    await choose(page, jpeg(photoWithPlace));
    const sent = await sending;
    const headers = await sent.allHeaders();
    expect(headers['content-type']).toBe('image/jpeg');
    expect(Object.keys(headers).filter((name) => /cookie|shown-person|xsrf|referer/.test(name))).toEqual([]);

    await expect(page.getByTestId('status')).toHaveText('Your photo is saved.');
    const { file, look } = await stored(page);
    expect(look).toEqual({ width: 80, height: 60, redTop: false, redRight: true });
    for (const hidden of [PLACE, 'Exif', 'ICC_PROFILE', 'Photoshop']) expect(file.includes(hidden)).toBe(false);

    await expectNoSidewaysScroll(page);
    await expectAccessible(page, errors);
});

test('story_2_6_shows_on_the_bottle_and_the_stash_only', async ({ page }) => {
    const errors = collectConsoleErrors(page);
    await openBottle(page);
    await page.getByLabel('Store').fill('Corner shop');
    await addPhoto(page);
    // What was typed in the form is still there.
    await expect(page.getByLabel('Store')).toHaveValue('Corner shop');

    // The store isn't saved, only the photo, so leaving asks.
    page.once('dialog', (dialog) => void dialog.accept());
    await page.getByRole('link', { name: /^Back to/ }).click();
    await expect(page.getByTestId('bottle').getByRole('img', { name: 'Your photo of this bottle' })).toBeVisible();
    await expect(page.getByRole('link', { name: /^Add a photo/ })).toHaveCount(0);
    await expectNoSidewaysScroll(page);
    await expectAccessible(page, errors);

    await page.goto('/shelf');
    await expect(photo(page)).toBeVisible();
    await expectNoSidewaysScroll(page);
    await expectAccessible(page, errors);

    await page.goto('/catalog?q=Lantern+Moth+Barrel');
    await expect(page.getByTestId('result').first()).toBeVisible();
    await expect(photo(page)).toHaveCount(0);
});

test('story_2_6_the_stash_shows_the_drawing_when_a_photo_does_not_load', async ({ page }) => {
    await openBottle(page);
    await addPhoto(page);
    await page.goto('/shelf');
    await page.getByRole('button', { name: 'Grid', exact: true }).click();
    const slot = page.getByTestId('slot');
    await expect(photo(slot)).toBeVisible();
    await slot.click();
    await expect(photo(page)).toHaveCount(2);

    // What storage answers once a link has run out.
    await page.route(`${STORAGE}**`, (route) => route.fulfill({ status: 403 }));
    await page.reload();
    await expect(slot.getByTestId('bottle-illustration')).toBeVisible();
    await slot.click();
    await expect(photo(page)).toHaveCount(0);
    await expect(page.getByTestId('bottle-illustration')).toHaveCount(2);
    await page.keyboard.press('Escape');
    await page.getByRole('button', { name: 'List', exact: true }).click();
    await expect(page.getByTestId('shelf-row').getByTestId('bottle-illustration')).toBeVisible();
});

test('story_2_6_a_photo_on_its_way_leaves_no_empty_space', async ({ page }) => {
    await openBottle(page);
    await addPhoto(page);
    let answer = () => {};
    const held = new Promise<void>((resolve) => (answer = resolve));
    await page.route(`${STORAGE}**`, async (route) => {
        await held;
        await route.continue();
    });
    const color = () => photo(page).evaluate((image) => getComputedStyle(image).backgroundColor);
    // Not reload(): that waits for the photo.
    await page.goto(page.url(), { waitUntil: 'domcontentloaded' });
    await expect(photo(page)).toBeVisible();
    expect((await photo(page).boundingBox())!.height).toBe(320);
    expect(await color()).not.toBe('rgba(0, 0, 0, 0)');
    await page.goto('/shelf', { waitUntil: 'domcontentloaded' });
    const row = page.getByTestId('shelf-row');
    await expect(row.getByTestId('bottle-illustration')).toBeVisible();
    answer();
    await expect(row.getByTestId('bottle-illustration')).toHaveCount(0);
    await expect(photo(row)).toBeVisible();

    // Its next address, which is slow again, doesn't bring the drawing back.
    const before = (await photo(row).getAttribute('src'))!;
    await page.route(`${STORAGE}**`, () => {});
    await page.waitForTimeout(1100);
    await row.getByRole('button', { name: /^Open/ }).click();
    await expect(photo(row)).not.toHaveAttribute('src', before);
    await expect(row.getByTestId('bottle-illustration')).toHaveCount(0);
});

test('story_2_6_replace_and_remove', async ({ page }) => {
    await openBottle(page);
    await addPhoto(page);
    const first = await photo(page).getAttribute('src');
    const file = new URL(first!).pathname;

    await choose(page, jpeg(phonePhoto()));
    // Not the whole address: every answer has a new one for the same photo.
    await expect.poll(async () => (await photo(page).getAttribute('src'))!.includes(file)).toBe(false);
    expect((await stored(page)).look.width).toBe(80);
    // The old file goes right after the answer.
    await expect.poll(async () => (await page.request.get(first!)).status()).toBe(404);

    const second = await photo(page).getAttribute('src');
    await page.getByTestId('remove-photo').click();
    await page.getByTestId('remove-photo-confirm').click();
    await expect(page.getByTestId('status')).toHaveText('The photo is removed.');
    await expect(photo(page)).toHaveCount(0);
    await expect.poll(async () => (await page.request.get(second!)).status()).toBe(404);
});

test('story_2_6_large_and_see_through_pictures_become_small_jpegs', async ({ page }) => {
    await openBottle(page);
    const made = await page.evaluate(async () => {
        const canvas = document.createElement('canvas');
        canvas.width = 2400;
        canvas.height = 3200;
        canvas.getContext('2d')!.fillRect(0, 3000, 2400, 200);
        const blob = await new Promise<Blob | null>((done) => canvas.toBlob(done, 'image/png'));

        return Array.from(new Uint8Array(await blob!.arrayBuffer()));
    });
    await choose(page, { name: 'cut-out.png', mimeType: 'image/png', buffer: Buffer.from(made) });
    await expect(photo(page)).toBeVisible();
    const { file, look } = await stored(page);
    expect([look.width, look.height]).toEqual([1200, 1600]);
    expect(file.subarray(0, 3)).toEqual(Buffer.from([0xff, 0xd8, 0xff]));
});

test('story_2_6_iphone_photo_is_saved_or_refused_clearly', async ({ page }) => {
    await openBottle(page);
    await choose(page, 'e2e/fixtures/bottle.heic');
    const refused = page.getByText("This browser can't open that file as a photo. Choose a JPEG or PNG.");
    await expect(refused.or(photo(page))).toBeVisible();
    if (await photo(page).isVisible()) {
        expect((await stored(page)).look).toEqual({ width: 300, height: 400, redTop: true, redRight: false });
    }
});

test('story_2_6_not_a_photo_is_refused', async ({ page }) => {
    await openBottle(page);
    await choose(page, { name: 'notes.jpg', mimeType: 'image/jpeg', buffer: Buffer.from('Not a picture.') });
    await expect(page.getByText("This browser can't open that file as a photo.")).toBeVisible();
    await expect(page.getByRole('button', { name: 'Try again' })).toHaveCount(0);
    await addPhoto(page);
});

test('story_2_6_failed_sending_can_be_tried_again', async ({ page }) => {
    await openBottle(page);
    // Storage can't be reached.
    await page.route(`${STORAGE}**`, (route) =>
        route.request().method() === 'PUT' ? route.abort() : route.continue(),
    );
    await choose(page, jpeg(picture));
    await expect(page.getByText("Couldn't send your photo. Check your connection and try again.")).toBeVisible();
    await page.unroute(`${STORAGE}**`);

    // And now the app can't.
    await page.route('**/photo', (route) => route.abort());
    await page.getByRole('button', { name: 'Try again' }).click();
    await expect(page.getByTestId('request-problem')).toContainText("Couldn't reach Bourbon Rack.");
    await expect(photo(page)).toHaveCount(0);
    await page.unroute('**/photo');

    await page.getByRole('button', { name: 'Try again' }).click();
    await expect(page.getByTestId('status')).toHaveText('Your photo is saved.');
    await expect(page.getByRole('button', { name: 'Try again' })).toHaveCount(0);
});

test('story_2_6_leaving_while_it_sends_asks_first', async ({ page }) => {
    await openBottle(page);
    let release = () => {};
    const held = new Promise<void>((done) => (release = done));
    await page.route(`${STORAGE}**`, async (route) => {
        if (route.request().method() === 'PUT') await held;
        await route.continue();
    });
    await choose(page, jpeg(picture));
    await expect(page.getByText('Sending your photo…')).toBeVisible();

    const question = page.waitForEvent('dialog');
    const leaving = page.getByRole('link', { name: /^Back to/ }).click();
    const dialog = await question;
    expect(dialog.message()).toBe("Your photo isn't saved yet. Leave anyway?");
    await dialog.dismiss();
    await leaving;
    release();
    await expect(page.getByTestId('status')).toHaveText('Your photo is saved.');
});

test('story_2_6_old_tab_does_not_replace_a_newer_photo', async ({ page, context }) => {
    await openBottle(page);
    const other = await context.newPage();
    await other.goto(page.url());
    await addPhoto(other);
    const newer = (await photo(other).getAttribute('src'))!.split('?')[0]!;

    await choose(page, jpeg(phonePhoto()));
    await expect(page.getByTestId('status')).toContainText("so yours wasn't saved");
    expect(await photo(page).getAttribute('src')).toContain(newer);
});
