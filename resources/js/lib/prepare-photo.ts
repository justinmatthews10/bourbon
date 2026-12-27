/** As in src/photos/jpeg.rs and src/photos/files.rs, which refuse anything larger. */
const LONGEST_SIDE = 1600;
const MOST_BYTES = 2_000_000;

const CANT_OPEN = "This browser can't open that file as a photo. Choose a JPEG or PNG.";

/** Its message is for the person. */
export class PhotoProblem extends Error {}

const TYPE = 'image/jpeg';

/** An `img`, because it turns a sideways photo upright. iPhone photos (HEIC) open only in browsers that know them. */
async function open(file: Blob) {
    const image = new Image();
    const url = URL.createObjectURL(file);
    try {
        // Not `decode()`, which fails on very large photos in Safari.
        await new Promise((opened, failed) => {
            image.onload = opened;
            image.onerror = failed;
            image.src = url;
        });
    } catch {
        throw new PhotoProblem(CANT_OPEN);
    } finally {
        URL.revokeObjectURL(url);
    }
    if (!image.naturalWidth || !image.naturalHeight) throw new PhotoProblem(CANT_OPEN);

    return image;
}

function draw(image: HTMLImageElement) {
    const { naturalWidth: width, naturalHeight: height } = image;
    const scale = Math.min(1, LONGEST_SIDE / Math.max(width, height));
    const canvas = document.createElement('canvas');
    canvas.width = Math.max(1, Math.round(width * scale));
    canvas.height = Math.max(1, Math.round(height * scale));
    const pen = canvas.getContext('2d');
    if (!pen) throw new PhotoProblem(CANT_OPEN);
    // A JPEG has no see-through parts. Without this they'd turn black.
    pen.fillStyle = 'white';
    pen.fillRect(0, 0, canvas.width, canvas.height);
    pen.drawImage(image, 0, 0, canvas.width, canvas.height);

    return canvas;
}

/**
 * Only the parts of a JPEG that draw the picture. A new drawing doesn't have the photo's own hidden data any more, but
 * browsers add some of theirs.
 */
export function pictureOnly(jpeg: Uint8Array<ArrayBuffer>) {
    const view = new DataView(jpeg.buffer, jpeg.byteOffset, jpeg.byteLength);
    const kept = [jpeg.subarray(0, 2)];
    let at = 2;
    // FF DA starts the pixels, which go on to the end.
    while (view.getUint16(at) !== 0xffda) {
        const kind = view.getUint8(at + 1);
        const next = at + 2 + view.getUint16(at + 2);
        const isExtra = (kind > 0xe0 && kind <= 0xef) || kind === 0xfe;
        if (!isExtra) kept.push(jpeg.subarray(at, next));
        at = next;
    }
    kept.push(jpeg.subarray(at));

    return new Blob(kept, { type: TYPE });
}

/** Makes a small, upright JPEG that holds nothing but the picture: not where or when it was taken, or with what. */
export async function preparePhoto(file: Blob) {
    const canvas = draw(await open(file));
    for (const quality of [0.85, 0.7, 0.5]) {
        const drawn = await new Promise<Blob | null>((done) => canvas.toBlob(done, TYPE, quality));
        // A browser that can't make a JPEG makes something else.
        if (drawn?.type !== TYPE) throw new PhotoProblem(CANT_OPEN);
        const photo = pictureOnly(new Uint8Array(await drawn.arrayBuffer()));
        if (photo.size <= MOST_BYTES) return photo;
    }
    throw new PhotoProblem('That photo is too big. Try another one.');
}
