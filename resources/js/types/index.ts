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
    | 'cask_strength';

/** How hard a bourbon is to find. The app shows it as rarity. */
export type Availability = 'everyday' | 'wide' | 'limited' | 'allocated' | 'discontinued';

export type PriceRange = '$' | '$$' | '$$$' | '$$$$';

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
            auth: { user: User | null; admin: boolean };
            /** A one-time message from the page before, such as why Google login didn't work. */
            status: string | null;
        };
    }
}
