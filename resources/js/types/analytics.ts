import type { StashBourbon } from '@/lib/stash';
import type { Product, Style } from '@/types';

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

/** What the shelf costs at store prices (story 7.13). */
export interface AtStorePrices {
    /** Whole dollars, already rounded, like "640". `null` when no bottle counts, which isn't $0. */
    total: string | null;
    /** Sealed or open bottles with neither an own value nor a store price. */
    not_counted: number;
    /** Sealed or open bottles with an own value. */
    own_values: number;
    /** Of the store prices in the total, as `2026-12-01`. `null` when it has none. */
    oldest_price_on: string | null;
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

/** Loved whiskeys with one bottle left or none (story 7.8). */
export interface BuyAgain {
    /** At most 10. The most stars first. */
    whiskeys: {
        id: number;
        /** The average of their ratings, 4 or more. */
        stars: string;
        /** Sealed or open bottles. */
        on_shelf: 0 | 1;
        /** Whether they ever had a bottle, finished ones included. */
        had_bottle: boolean;
        /** For their newest bottle with a price. `null` without one. */
        last_paid: string | null;
    }[];
    /** Also those that didn't fit. */
    total: number;
}

/** Whiskeys on the shelf without a rating (story 7.9). */
export interface NotTried {
    /** At most 10. Those with an open bottle first. */
    whiskeys: { id: number; is_open: boolean }[];
    /** Also those that didn't fit. */
    total: number;
    /** Whiskeys with a sealed or open bottle, rated or not. */
    on_shelf: number;
}

/** Whose whiskey fills the shelf (story 7.10). */
export interface Distilleries {
    chart: {
        /** At most 8, the most bottles first. */
        distilleries: ({ name: string } & DistilleryFigures)[];
        /** How many have as many bottles as the first one, itself and those that didn't fit included. */
        tied: number;
        /** Bottles whose maker bought the whiskey from someone else, or doesn't say. */
        bought_in: DistilleryFigures | null;
    } | null;
}

export interface DistilleryFigures {
    bottles: number;
    /** The average of all their ratings. `null` without any. */
    stars: string | null;
}

/** How hard to find the bottles on the shelf are (story 7.11). */
export interface Rarities {
    /** Sealed or open bottles that are Common, Uncommon, Rare, Epic, and Legendary. */
    chart: [number, number, number, number, number] | null;
    /** Sealed or open bottles of a whiskey without a rarity. */
    not_counted: number;
}

/** Styles with 2 or more rated whiskeys (story 7.12). */
export interface BestStyles {
    /** The page puts those with the same place and number of whiskeys in order by the name people see. */
    chart:
        | {
              style: Style;
              /** By stars before rounding, so two that look the same can be 1 and 2. */
              place: number;
              /** The average of its whiskeys' own averages. */
              stars: string;
              whiskeys: number;
          }[]
        | null;
    /** Rated whiskeys without a style. */
    not_counted: number;
}

/** What the lists say about a whiskey. */
export type ListedWhiskey = Product & Pick<StashBourbon, 'my_photo_url'>;

/** `/analytics` */
export interface AnalyticsProps {
    /** `null` for someone who never had a bottle. */
    summary: Summary | null;
    at_store_prices: AtStorePrices;
    buy_again: BuyAgain;
    not_tried: NotTried;
    distilleries: Distilleries;
    styles: Styles;
    best_styles: BestStyles;
    rarities: Rarities;
    price_and_rating: PriceAndRating;
    flavors: Flavors;
    proof: Proof;
    /** Those in the two lists, by id. */
    whiskeys: Record<number, ListedWhiskey>;
}
