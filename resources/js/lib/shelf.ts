import type { BottleCounts, BottleStatus, ShelfState } from '@/types/shelf';

/** In the order of the tabs. */
export const shelfStates: ShelfState[] = ['owned', 'tasted', 'wishlist'];

export const stateNames: Record<ShelfState, string> = { owned: 'Owned', tasted: 'Tasted', wishlist: 'Wishlist' };

export const statusNames: Record<BottleStatus, string> = { sealed: 'Sealed', open: 'Open', finished: 'Finished' };

/**
 * "2 sealed · 1 open". Finished ones only count once nothing else is left, unless the person is looking for those. Empty
 * without bottles.
 */
export function describeBottles({ sealed, open, finished }: BottleCounts, alwaysFinished = false) {
    const left = [sealed && `${sealed} sealed`, open && `${open} open`].filter(Boolean);

    return [...left, finished > 0 && (alwaysFinished || left.length === 0) && `${finished} finished`]
        .filter(Boolean)
        .join(' · ');
}

/** "Owned · 2 sealed · 1 open". */
export const describeShelf = (state: ShelfState, counts: BottleCounts, alwaysFinished = false, theirs = false) =>
    [
        state === 'wishlist' ? `On ${theirs ? 'their' : 'your'} wishlist` : stateNames[state],
        describeBottles(counts, alwaysFinished),
    ]
        .filter(Boolean)
        .join(' · ');

export const addAddress = (product: number, state?: ShelfState) =>
    `/catalog/${product}/shelf/create${state ? `?state=${state}` : ''}`;

/** The catalog, to find the one to add. */
export const findAddress = (state: ShelfState) => `/catalog?add=${state}`;

/** A bourbon's page with its rating form open. */
export const rateAddress = (product: number) => `/catalog/${product}?rate=true`;
