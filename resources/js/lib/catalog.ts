import { router } from '@inertiajs/react';
import { useEffect, useState } from 'react';

import { rarityWord } from '@/components/rarity';
import { styleNames } from '@/lib/bourbon';
import type { Availability, PriceRange, Style } from '@/types';
import type { ShelfState } from '@/types/shelf';

export const kindNames = {
    bourbon: 'Bourbon',
    rye: 'Rye',
    tennessee: 'Tennessee',
    other_american: 'Other American',
    scotch: 'Scotch',
    irish: 'Irish',
    canadian: 'Canadian',
    japanese: 'Japanese',
    elsewhere: 'From elsewhere',
};

/** The ones that don't already say what kind of whiskey it is. */
export const offeredStyles: Style[] = [
    'straight_bourbon',
    'bottled_in_bond',
    'wheated',
    'high_rye',
    'small_batch',
    'single_barrel',
    'cask_strength',
];

/** As in docs/product/catalog.md. */
export const priceNames: Record<PriceRange, string> = {
    $: '$ (under $35)',
    $$: '$$ ($35 to $57.99)',
    $$$: '$$$ ($58 to $100)',
    $$$$: '$$$$ (over $100)',
};

/** From the first number up to the next one. */
export const proofNames = {
    under_90: 'Under 90 proof',
    '90': '90 to 99.9 proof',
    '100': '100 to 109.9 proof',
    '110': '110 to 119.9 proof',
    '120': '120 proof and up',
};

/** In order. `Object.keys` puts the numbers first. */
export const proofRanges: (keyof typeof proofNames)[] = ['under_90', '90', '100', '110', '120'];

/** Everything in the stash counts, on any of its tabs. */
export const onShelfNames = { no: 'Not in my stash', yes: 'In my stash' };

/** `null` means any. */
export interface Filters {
    kind: keyof typeof kindNames | null;
    style: Style | null;
    rarity: Availability | null;
    price: PriceRange | null;
    proof: keyof typeof proofNames | null;
    on_shelf: keyof typeof onShelfNames | null;
}

export const NO_FILTERS: Filters = { kind: null, style: null, rarity: null, price: null, proof: null, on_shelf: null };

export const sortNames = {
    name: 'Name A–Z',
    rarity: 'Rarity, rarest first',
    proof: 'Proof, highest first',
    age: 'Age, oldest first',
    price: 'Price, lowest first',
};

export type Sort = keyof typeof sortNames;

/** What the page shows. It's all in the address, so Back, reload and bookmarks bring it back. */
export interface Asked {
    q: string;
    /** The person came to rate one, not to add one. */
    rate: boolean;
    /** What they came from their stash to add. */
    add: ShelfState | null;
    filters: Filters;
    /** `null` is the best match first in a search, and by name without one. */
    sort: Sort | null;
}

export const PATH = '/catalog';

export function catalogAddress({ q, rate, add, filters, sort }: Asked, page = 1) {
    const query = new URLSearchParams({
        ...(q && { q }),
        ...(rate && { rate: 'true' }),
        ...(add && { add }),
        ...Object.fromEntries(Object.entries(filters).filter(([, value]) => value)),
        ...(sort && { sort }),
        ...(page > 1 && { page: String(page) }),
    }).toString();

    return query ? `${PATH}?${query}` : PATH;
}

/** What an address from `catalogAddress` asks for. */
function askedIn({ searchParams }: URL): Asked {
    const filters = Object.keys(NO_FILTERS).map((name) => [name, searchParams.get(name)]);

    return {
        q: searchParams.get('q') ?? '',
        rate: searchParams.has('rate'),
        add: searchParams.get('add') as ShelfState | null,
        filters: Object.fromEntries(filters) as unknown as Filters,
        sort: searchParams.get('sort') as Sort | null,
    };
}

/** Without a letter or digit it's no search, as in src/catalog/search_text.rs. */
const isSearch = (q: string) => /[\p{Alphabetic}\p{N}]/u.test(q);

/** A new search starts with the best match, whatever the order was before it. */
export function searchedFor(asked: Asked, typed: string): Asked {
    const q = isSearch(typed) ? typed : '';

    return { ...asked, q, sort: asked.q || !q ? asked.sort : null };
}

export const countFilters = (filters: Filters) => Object.values(filters).filter(Boolean).length;

/** "Rye, Epic, 100 to 109.9 proof". */
export function describeFilters({ kind, style, rarity, price, proof, on_shelf: onShelf }: Filters) {
    return [
        kind && kindNames[kind],
        style && styleNames[style],
        rarity && rarityWord(rarity),
        price,
        proof && proofNames[proof],
        onShelf && onShelfNames[onShelf].toLowerCase(),
    ]
        .filter(Boolean)
        .join(', ');
}

/**
 * What the person wants to see by now. While a choice loads, that's ahead of what the page shows. The next choice stops
 * that request, so it has to ask for both: every address on the page is built from this. `useWanted` in stash-wanted.ts
 * does the same for the stash, where changes to bottles come in between too.
 */
export function useWanted(shown: Asked, typed: string) {
    const [loading, setLoading] = useState<{ asked: Asked; replace: boolean }>();
    useEffect(() => {
        const stopListening = [
            router.on('start', ({ detail: { visit } }) => {
                if (visit.async) return;
                const isChoice = visit.url.pathname === PATH;
                setLoading(isChoice ? { asked: askedIn(visit.url), replace: visit.replace } : undefined);
            }),
            // One that's stopped finishes before the next one starts, and that one asks for both.
            router.on('finish', ({ detail: { visit } }) => {
                if (!visit.async && !visit.interrupted) setLoading(undefined);
            }),
        ];

        return () => stopListening.forEach((stop) => stop());
    }, []);

    const loaded = loading?.asked ?? shown;

    return {
        /** What was asked for last, without what's only in the search box. */
        loaded,
        /** The search box is ahead of any request. */
        wanted: searchedFor(loaded, typed.trim()),
        /** Whether Back should get a step for a choice that hasn't been answered yet. */
        addsStep: !!loading && !loading.replace,
    };
}
