import type { BottleCounts, BottleStatus, ShelfState } from '@/types/shelf';

export const stateNames: Record<ShelfState, string> = { owned: 'Owned', tasted: 'Tasted', wishlist: 'Wishlist' };

export const statusNames: Record<BottleStatus, string> = { sealed: 'Sealed', open: 'Open', finished: 'Finished' };

/** "2 sealed · 1 open". Finished ones only count once nothing else is left. Empty without bottles. */
export function describeBottles({ sealed, open, finished }: BottleCounts) {
    const left = [sealed && `${sealed} sealed`, open && `${open} open`].filter(Boolean).join(' · ');

    return left || (finished ? `${finished} finished` : '');
}

/** "Owned · 2 sealed · 1 open". */
export const describeShelf = (state: ShelfState, counts: BottleCounts) =>
    [state === 'wishlist' ? 'On your wishlist' : stateNames[state], describeBottles(counts)]
        .filter(Boolean)
        .join(' · ');

export const addAddress = (product: number, state?: ShelfState) =>
    `/catalog/${product}/shelf/create${state ? `?state=${state}` : ''}`;

/** A bourbon's page with its rating form open. */
export const rateAddress = (product: number) => `/catalog/${product}?rate=true`;
