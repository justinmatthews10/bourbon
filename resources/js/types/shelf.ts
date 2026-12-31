import type { StopperLetter } from '@/lib/stoppers';

export type ShelfState = 'owned' | 'tasted' | 'wishlist';

/** A tab of the stash page. Finished is only in one's own: friends see those whiskeys under Tasted. */
export type StashTab = ShelfState | 'finished';

export type BottleStatus = 'sealed' | 'open' | 'finished';

/** How many bottles of one bourbon the person has or had. */
export type BottleCounts = Record<BottleStatus, number>;

/** What lists of bourbons say about one that's on the person's shelf. */
export interface ShelfLine extends BottleCounts {
    state: ShelfState;
    last_finished_on: string | null;
    /** Ids of the bottles the one-tap buttons are about. */
    next_to_open: number | null;
    next_to_finish: number | null;
}

/** Someone's own photo of a bottle. The address works for a few minutes. */
export interface Photo {
    id: number;
    url: string;
}

/** What a person can fill in or change about one physical bottle. Days are written as `2026-05-20`. */
export interface BottleDetails {
    id: number;
    status: BottleStatus;
    /** `null` means not known, which isn't the same as free. */
    price: string | null;
    store: string | null;
    purchase_date: string | null;
    size_ml: number;
    opened_on: string | null;
    finished_on: string | null;
    /** Only for Blanton's. */
    stopper_letter: StopperLetter | null;
    photo: Photo | null;
}

/** One bottle on the bourbon's page. */
export interface Bottle extends BottleDetails {
    /** What the release's label says. */
    release: string | null;
}

/** The bourbon page's `mine`. */
export interface OnShelf extends BottleCounts {
    /** `null` means it isn't on the person's shelf. */
    state: ShelfState | null;
    /** Bottles or tastings that have to be removed before the bourbon can leave the shelf. */
    has_history: boolean;
    /** One page of them: open ones first, then sealed, then finished. */
    bottles: Bottle[];
    page: number;
    last_page: number;
}
