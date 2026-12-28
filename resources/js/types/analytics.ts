import type { Style } from '@/types';

// Amounts of money come as text with two decimals, like "45.50", and stars with one, like "4.3".
// A `chart` that is `null` has too little to draw yet.

/** What's on the shelf (story 7.1). */
export interface Summary {
    sealed: number;
    open: number;
    finished: number;
    /** For everything sealed or open. `null` when none of it has a price, which isn't $0. */
    paid: string | null;
    paid_not_counted: number;
    /** The average over the open bottles. `null` without an open bottle that has a price. */
    per_pour: string | null;
    per_pour_not_counted: number;
}

/** The last 12 months (story 7.2). */
export interface Spending {
    chart: {
        /** All 12, oldest first. */
        months: SpendingMonth[];
        /** Where in `months` the most was spent. `null` if everything was free. */
        highest: number | null;
    } | null;
    /** Bottles without a price, a purchase date, or both. */
    not_counted: number;
}

export interface SpendingMonth {
    /** Its first day: `2026-05-01`. */
    month: string;
    spent: string;
    /** Bottles with a price, $0 included. */
    bottles: number;
}

/** Rating against price paid (story 7.3). */
export interface PriceAndRating {
    chart: {
        /** By price, then by name. */
        whiskeys: PricedAndRated[];
        /** Where in `whiskeys` the best buy is. */
        best_buy: number;
    } | null;
    /** Whiskeys with a rating but no price. */
    not_counted: number;
}

export interface PricedAndRated {
    id: number;
    name: string;
    /** The average of what they paid. */
    price: string;
    /** The average of their ratings. */
    stars: string;
}

/** Flavors of the tastings of 4 stars and up (story 7.4). */
export interface Flavors {
    /** At most 8, the most used first. */
    chart: { name: string; tastings: number; /** Of all `loved` ones. */ percent: number }[] | null;
    /** Tastings of 4 stars and up. */
    loved: number;
    /** Those of them that have a flavor. */
    tagged: number;
}

/** How long an open bottle lasts (story 7.5). */
export interface BottleLife {
    chart: {
        median_days: number;
        /** Finished bottles that lasted under 30 days, 30 to 89, 90 to 179, 180 to 364, and 365 or more. */
        bins: [number, number, number, number, number];
    } | null;
    /** Finished without an opened date. */
    not_counted: number;
    /** Open the longest right now, also when there's no chart. */
    longest_open: { product_id: number; name: string; opened_on: string; days: number } | null;
}

/** How strong the bottles on the shelf are (story 7.6). */
export interface Proof {
    chart: {
        /** Sealed or open bottles under 90 proof, 90 to 99, 100 to 109, 110 to 119, 120 to 129, and 130 or more. */
        bins: [number, number, number, number, number, number];
        /** `bin` is a place in `bins`. `null` while no range has 2 tastings. */
        best_rated: { bin: number; stars: string } | null;
    } | null;
}

/** What kinds of whiskey fill the shelf (story 7.7). */
export interface Styles {
    /** The most bottles first. The page puts equal ones in order by the name people see. */
    chart: { style: Style; bottles: number }[] | null;
    /** Sealed or open bottles of a whiskey with a style. */
    counted: number;
    /** Sealed or open bottles of a whiskey without a style. */
    not_counted: number;
}

/** `/analytics` */
export interface AnalyticsProps {
    /** `null` for someone who never had a bottle. */
    summary: Summary | null;
    spending: Spending;
    price_and_rating: PriceAndRating;
    flavors: Flavors;
    bottle_life: BottleLife;
    proof: Proof;
    styles: Styles;
}
