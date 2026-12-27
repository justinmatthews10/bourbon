export type ShelfState = 'owned' | 'tasted' | 'wishlist';

export type BottleStatus = 'sealed' | 'open' | 'finished';

/** What lists of bourbons say about one that's on the person's shelf. */
export interface ShelfLine {
    state: ShelfState;
    sealed: number;
    open: number;
    finished: number;
    /** Ids of the bottles the one-tap buttons are about. */
    next_to_open: number | null;
    next_to_finish: number | null;
}

/** One physical bottle. Days are written as `2026-05-20`. */
export interface Bottle {
    id: number;
    status: BottleStatus;
    /** What the release's label says. */
    release: string | null;
    /** `null` means not known, which isn't the same as free. */
    price: string | null;
    store: string | null;
    purchase_date: string | null;
    size_ml: number;
    opened_on: string | null;
    finished_on: string | null;
}

/** The bourbon page's `mine`. */
export interface OnShelf {
    /** `null` means it isn't on the person's shelf. */
    state: ShelfState | null;
    /** Bottles or tastings that have to be removed before the bourbon can leave the shelf. */
    has_history: boolean;
    bottles: Bottle[];
}
