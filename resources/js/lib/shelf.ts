import { describeMonth } from '@/lib/dates';
import type { BottleCounts, BottleStatus, ShelfLine, ShelfState, StashTab } from '@/types/shelf';

/** In the order of the tabs. */
export const stashTabs: StashTab[] = ['owned', 'finished', 'tasted', 'wishlist'];

export const stateNames: Record<ShelfState, string> = { owned: 'Owned', tasted: 'Tasted', wishlist: 'Wishlist' };

export const tabNames: Record<StashTab, string> = { ...stateNames, finished: 'Finished' };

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

/** "Owned · 2 sealed · 1 open". With only finished bottles it's "Finished", like the tab it's under. */
export function describeShelf(state: ShelfState, counts: BottleCounts, alwaysFinished = false, theirs = false) {
    const { finished } = counts;
    if (state === 'tasted' && finished > 0) return finished === 1 ? 'Finished' : `Finished · ${finished} bottles`;

    return [
        state === 'wishlist' ? `On ${theirs ? 'their' : 'your'} wishlist` : stateNames[state],
        describeBottles(counts, alwaysFinished),
    ]
        .filter(Boolean)
        .join(' · ');
}

/** On the Finished tab: "Finished May 2026 · 1 sealed left", or "2 finished, last in May 2026". */
export function describeFinished({ state, sealed, open, finished, last_finished_on: last }: ShelfLine) {
    const month = last && describeMonth(last);
    const left = describeBottles({ sealed, open, finished: 0 });

    return [
        finished === 1
            ? ['Finished', month].filter(Boolean).join(' ')
            : [`${finished} finished`, month && `last in ${month}`].filter(Boolean).join(', '),
        left && `${left} left`,
        state === 'wishlist' && 'on your wishlist',
    ]
        .filter(Boolean)
        .join(' · ');
}

export const addAddress = (product: number, state?: ShelfState) =>
    `/catalog/${product}/shelf/create${state ? `?state=${state}` : ''}`;

/** The catalog, to find the one to add. */
export const findAddress = (state: ShelfState) => `/catalog?add=${state}`;

/** A bourbon's page with its rating form open. */
export const rateAddress = (product: number) => `/catalog/${product}?rate=true`;
