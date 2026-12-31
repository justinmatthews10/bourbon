import type { BottleStatus } from '@/types/shelf';

export interface User {
    /** Tells people apart. Names and emails can change. */
    id: number;
    name: string;
    email: string;
}

export type Style =
    | 'bourbon'
    | 'straight_bourbon'
    | 'bottled_in_bond'
    | 'wheated'
    | 'high_rye'
    | 'small_batch'
    | 'single_barrel'
    | 'cask_strength'
    | 'rye_whiskey'
    | 'straight_rye'
    | 'tennessee'
    | 'wheat_whiskey'
    | 'american_single_malt'
    | 'american_whiskey'
    | 'scotch_single_malt'
    | 'scotch_blended'
    | 'irish'
    | 'canadian'
    | 'japanese'
    | 'world_whisky';

/** How hard a bourbon is to find. The app shows it as rarity. */
export type Availability = 'everyday' | 'wide' | 'limited' | 'allocated' | 'discontinued';

export type PriceRange = '$' | '$$' | '$$$' | '$$$$';

/** In percent. */
export type Mashbill = Record<'corn' | 'rye' | 'wheat' | 'barley', number>;

export type ReleaseKind = 'batch' | 'year' | 'pick';

export interface Release {
    id: number;
    kind: ReleaseKind;
    label: string;
    /** `null` means the same as the bourbon itself, and so for `availability`. */
    proof: string | null;
    availability: Availability | null;
}

/** A bourbon as search results show it. */
export interface Product {
    id: number;
    name: string;
    brand: string;
    styles: Style[];
    proof: string;
    /** `null` means no age statement. */
    age_years: number | null;
    /** `null` until an admin approves it. */
    availability: Availability | null;
    /** Set only on the person's own suggestions that aren't in the catalog. */
    review: 'pending' | 'rejected' | null;
    /** `null` means the app draws the bottle. */
    photo_url: string | null;
}

declare module '@inertiajs/core' {
    export interface InertiaConfig {
        sharedPageProps: {
            /** The app's name. Not `name`, which a page's own value would replace. */
            app_name: string;
            auth: { user: User | null; admin: boolean };
            /** Whether a request waits, or friends did something since Friends was last opened. */
            friends_news: boolean;
            /** When the server made this page, in milliseconds. */
            made_at: number;
            /** A one-time message from the page before, such as why Google login didn't work. */
            status: string | null;
            /** `null` when there's no place to keep people's own photos. */
            photos: { most_bytes: number } | null;
        };
        /** What goes with that message. */
        flashDataType: {
            /** The bottle whose last move can be undone. */
            undo?: { bottle: number; shown: BottleStatus };
            /** Where to send a photo (components/bottle-photo.tsx). */
            upload?: { id: number; url: string; type: string };
            /** The page stays where it was scrolled to. */
            stays?: boolean;
            /** Bottles were just added (components/added-panel.tsx). */
            added?: { product: number; message: string };
            /** The id of a whiskey that was just sent for review (components/added-panel.tsx). */
            sent?: number;
            /** The id of a bourbon to rate next. */
            rate?: number;
            /** What an unfinished suggestion looks like (pages/Suggestions/Create.tsx). */
            matches?: unknown[];
            /** What the person tried to change was removed already (lib/already-gone.ts). */
            gone?: boolean;
            /** They opened the page of someone who isn't a friend anymore. */
            no_friend_page?: boolean;
        };
    }
}
