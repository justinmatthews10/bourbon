import type { Product } from '@/types';

/** How wide a capital of the display font is, for a font size of 1. SVG text doesn't wrap or shrink by itself. */
const LETTER = 0.74;
const LINE = 1.08;
const MOST_LINES = 3;
const LARGEST = 17;

export interface BottleWords {
    /** The brand, in large letters. */
    title: string;
    /** What tells it from the brand's other bottles. */
    rest: string;
}

/** `Weller 12 Year` has the brand W.L. Weller, so then the whole name is the title. */
export function bottleWords({ name, brand }: Pick<Product, 'name' | 'brand'>): BottleWords {
    if (name.toLowerCase().startsWith(`${brand.toLowerCase()} `))
        return { title: brand, rest: name.slice(brand.length + 1) };

    return { title: name, rest: '' };
}

/** The most even way to put the words on this many lines or fewer. */
function wrap(text: string, longest: number) {
    const lines: string[] = [];
    for (const word of text.split(/\s+/)) {
        const last = lines.at(-1);
        if (last !== undefined && `${last} ${word}`.length <= longest) lines[lines.length - 1] = `${last} ${word}`;
        else lines.push(word);
    }

    return lines;
}

function largest(text: string, width: number, height: number, most: number) {
    let best = { lines: [text], size: 0 };
    for (let longest = 4; longest <= text.length + 3; longest += 1) {
        const lines = wrap(text, longest);
        if (lines.length > MOST_LINES) continue;
        const widest = Math.max(...lines.map((line) => line.length));
        const size = Math.min(most, width / (widest * LETTER), height / (lines.length * LINE));
        if (size > best.size) best = { lines, size };
    }

    return best;
}

/** Lines that fill the label without leaving it. `bottom` is where each stands, from the top of the first. */
export function fitLines({ title, rest }: BottleWords, width: number, height: number) {
    const big = largest(title, width, rest ? height * 0.64 : height, LARGEST);
    const little = rest ? largest(rest, width, height * 0.32, Math.min(9, big.size * 0.75)) : null;
    const lines: { text: string; size: number; bottom: number }[] = [];
    let y = 0;
    for (const { lines: texts, size } of little ? [big, little] : [big]) {
        for (const text of texts) {
            y += size * LINE;
            lines.push({ text, size, bottom: y - size * 0.2 });
        }
        y += 2;
    }

    return { lines, height: y - 2 };
}
