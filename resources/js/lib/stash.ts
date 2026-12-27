import type { Product } from '@/types';
import type { ShelfLine, ShelfState } from '@/types/shelf';

/** A bourbon on the stash page. */
export interface StashBourbon extends Product, ShelfLine {
    /** Their latest. `null` without one. */
    my_rating: string | null;
}

/** What the page shows. It's all in the address, so Back, reload and bookmarks bring it back. */
export interface Asked {
    tab: ShelfState;
    q: string;
}

export function stashAddress({ tab, q }: Asked, page = 1) {
    const query = new URLSearchParams({
        ...(tab !== 'owned' && { tab }),
        ...(q && { q }),
        ...(page > 1 && { page: String(page) }),
    }).toString();

    return query ? `/shelf?${query}` : '/shelf';
}

/** The words that find finished bottles, as in `means_finished` in src/stash/listing.rs. */
export const meansFinished = (q: string) => ['killed', 'finished'].includes(q.toLowerCase());
