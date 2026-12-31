import { useState } from 'react';

import { DrawnBottle } from '@/components/drawn-bottle';
import { lookFor } from '@/lib/bottles/looks';
import { cn } from '@/lib/utils';
import type { Product, Style } from '@/types';

/** The most telling style comes first: it picks the color when a bourbon has several. */
const bands: [Style, string][] = [
    ['bottled_in_bond', 'fill-(--bottle-bonded)'],
    ['wheated', 'fill-(--bottle-wheated)'],
    ['high_rye', 'fill-(--bottle-high-rye)'],
    ['straight_rye', 'fill-(--bottle-high-rye)'],
    ['rye_whiskey', 'fill-(--bottle-high-rye)'],
    ['cask_strength', 'fill-(--bottle-cask-strength)'],
    ['single_barrel', 'fill-(--bottle-single-barrel)'],
    ['small_batch', 'fill-(--bottle-small-batch)'],
    ['straight_bourbon', 'fill-(--bottle-straight)'],
    ['bourbon', 'fill-(--bottle-bourbon)'],
];

const LINE_LENGTH = 11;
const MOST_LINES = 4;

const shorten = (text: string) => (text.length > LINE_LENGTH ? `${text.slice(0, LINE_LENGTH - 1)}…` : text);

/** Breaks a name into lines that fit the label. SVG text doesn't wrap by itself. */
function labelLines(name: string) {
    const lines: string[] = [];
    for (const word of name.split(/\s+/)) {
        const last = lines.at(-1);
        if (last !== undefined && `${last} ${word}`.length <= LINE_LENGTH) lines[lines.length - 1] = `${last} ${word}`;
        else lines.push(word);
    }
    if (lines.length > MOST_LINES) lines.splice(MOST_LINES - 1, Infinity, `${lines[MOST_LINES - 1]}…`);

    return lines.map(shorten);
}

interface DrawingProps {
    product: Product;
    small: boolean;
    empty: boolean;
    className?: string;
}

/** For a brand we haven't drawn. Hidden from screen readers: the name and style are beside it. */
function BottleIllustration({ product, small, empty, className }: DrawingProps) {
    const band = bands.find(([style]) => product.styles.includes(style))?.[1] ?? 'fill-(--bottle-bourbon)';
    const lines = labelLines(product.name);

    return (
        <svg aria-hidden="true" data-testid="bottle-illustration" viewBox="0 0 120 200" className={className}>
            <rect x="46" y="4" width="28" height="22" rx="4" className={band} />
            <path
                d="M49 26h22v30c0 10 33 14 33 36v92a12 12 0 0 1-12 12H28a12 12 0 0 1-12-12V92c0-22 33-26 33-36z"
                className={empty ? 'fill-(--bottle-empty)' : 'fill-(--bottle-glass)'}
            />
            <rect x="16" y="100" width="88" height="76" className="fill-(--bottle-label)" />
            <rect x="16" y="100" width="88" height="8" className={band} />
            <rect x="16" y="168" width="88" height="8" className={band} />
            {small ? (
                <path d="M34 126h52M34 138h52M44 150h32" strokeWidth="5" className="stroke-(--bottle-ink)" />
            ) : (
                <text textAnchor="middle" className="fill-(--bottle-ink) font-display text-[10px] font-medium">
                    {lines.map((line, index) => (
                        <tspan key={index} x="60" y={142 + (index - (lines.length - 1) / 2) * 13}>
                            {line}
                        </tspan>
                    ))}
                </text>
            )}
        </svg>
    );
}

/** The licensed photo if there is one that loads, otherwise our drawing. Give it a size, so nothing jumps. */
export function BottleImage({
    product,
    small = false,
    empty = false,
    className,
}: {
    product: Product;
    /** Beside the name in a list, where the picture adds nothing for a screen reader. */
    small?: boolean;
    /** Draws it without whiskey. */
    empty?: boolean;
    className?: string;
}) {
    const [brokenUrl, setBrokenUrl] = useState<string | null>(null);

    if (!product.photo_url || product.photo_url === brokenUrl) {
        const look = lookFor(product);
        if (look)
            return <DrawnBottle product={product} look={look} small={small} empty={empty} className={className} />;

        return <BottleIllustration product={product} small={small} empty={empty} className={className} />;
    }

    return (
        <img
            src={product.photo_url}
            alt={small ? '' : `Bottle of ${product.name}`}
            data-testid="bottle-photo"
            loading={small ? 'lazy' : undefined}
            onError={() => setBrokenUrl(product.photo_url)}
            className={cn('object-contain', className)}
        />
    );
}
