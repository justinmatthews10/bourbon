import { styleNames } from '@/lib/bourbon';
import { statusNames, tabNames } from '@/lib/shelf';
import type { Mashbill, Product, Style } from '@/types';
import { firstName } from '@/lib/friends';
import type { FriendNote, FriendProfile, Mark, Overlap } from '@/types/friends';
import type { BottleStatus, ShelfLine, ShelfState, StashTab } from '@/types/shelf';

/** A bourbon on the stash page. */
export interface StashBourbon extends Product, ShelfLine {
    /** The latest of whoever's stash it is. `null` without one. */
    my_rating: string | null;
    /** Their own photo of one of their bottles. A friend's is always `null`. */
    my_photo_url: string | null;
    /** Its stopper has a letter that counts toward the set. */
    has_stopper_letter: boolean;
    /** `null` means undisclosed. */
    mashbill: Mashbill | null;
    /** Only in a friend's stash: what the person looking has of it. `null` when it isn't on their shelf. */
    mine?: { state: ShelfState; rating: string | null; mark: Mark | null } | null;
    /** Only in a friend's stash: what they said with their latest rating. */
    flavors?: string[];
    note?: FriendNote | null;
}

/** Whose stash a page shows. A friend's has other words and no buttons that change it. */
export interface Whose {
    theirs: boolean;
    /** `false` when a friend keeps their stash private: then nothing says anything about ratings or bottles. */
    showsStash: boolean;
    /** The friend's first name. Empty in one's own. */
    name: string;
    /** One's own, the way friends see it: nothing to compare, to change or to leave the page by. */
    preview: boolean;
}

export const MINE: Whose = { theirs: false, showsStash: true, name: '', preview: false };

export const ofFriend = ({ friend, shares }: FriendProfile, preview = false): Whose => ({
    theirs: true,
    showsStash: shares.stash,
    name: firstName(friend.name),
    preview,
});

export const overlapNames: Record<Overlap, string> = { want: 'You want', new: 'New to you', both: 'Both own' };

/** How many whiskeys each leaves. `null` for one that can't apply to what's listed. */
export type Chips = Record<Overlap, number | null>;

/** `null` means any. */
export interface Filters {
    /** Only while searching: otherwise it's the tab. */
    state: StashTab | null;
    status: BottleStatus | null;
    style: Style | null;
    distillery: string | null;
    /** At least this many stars, `1` to `5`, or `none` for not rated. */
    rating: string | null;
    /** Only in a friend's stash. */
    compare?: Overlap | null;
}

/** What's on the person's shelf, so what's worth filtering by. */
export interface Choices {
    statuses: BottleStatus[];
    styles: Style[];
    distilleries: string[];
    best_rating: string | null;
    unrated: boolean;
}

export type Sort = 'recently_added' | 'name' | 'my_rating' | 'rarity' | 'proof' | 'open_first';

export const sortNames: Record<Sort, string> = {
    recently_added: 'Recently added',
    name: 'Name A–Z',
    my_rating: 'My rating',
    rarity: 'Rarity',
    proof: 'Proof',
    open_first: 'Open first',
};

/** What the page shows. It's all in the address, so Back, reload and bookmarks bring it back. */
export interface Asked {
    /** The page's own: `/shelf`, or a friend's. */
    path: string;
    tab: StashTab;
    q: string;
    filters: Filters;
}

/** What a friend shares, as the numbers on the tabs. */
export const totalsOf = ({ counts, wished }: FriendProfile): Record<StashTab, number | null> => ({
    // Private, whatever they share.
    finished: null,
    owned: counts?.owned ?? null,
    tasted: counts?.tasted ?? null,
    wishlist: wished,
});

export const NO_FILTERS: Filters = {
    state: null,
    status: null,
    style: null,
    distillery: null,
    rating: null,
    compare: null,
};

export const countFilters = (filters: Filters) => Object.values(filters).filter(Boolean).length;

export function stashAddress({ path, tab, q, filters }: Asked, page = 1) {
    const query = new URLSearchParams({
        ...(tab !== 'owned' && { tab }),
        ...(q && { q }),
        ...Object.fromEntries(Object.entries(filters).filter(([, value]) => value)),
        ...(page > 1 && { page: String(page) }),
    }).toString();

    return query ? `${path}?${query}` : path;
}

/** What an address from `stashAddress` asks for. */
export function askedIn({ pathname, searchParams }: URL): Asked {
    const filters = Object.keys(NO_FILTERS).map((name) => [name, searchParams.get(name)]);

    return {
        path: pathname.replace(/\/sort$/, ''),
        tab: (searchParams.get('tab') ?? 'owned') as StashTab,
        q: searchParams.get('q') ?? '',
        filters: Object.fromEntries(filters) as Filters,
    };
}

/** The words that find one's own finished bottles, as in `means_finished` in src/stash/listing.rs. */
export const meansFinished = (q: string) => ['killed', 'finished'].includes(q.toLowerCase());

export function describeRatingChoice(rating: string) {
    if (rating === 'none') return 'Not rated';
    if (rating === '5') return '5 stars';

    return `${rating} ${rating === '1' ? 'star' : 'stars'} and up`;
}

/** "Open bottles, Wheated". */
export function describeFilters({ state, status, style, distillery, rating, compare }: Filters) {
    return [
        state && tabNames[state],
        status && `${statusNames[status]} bottles`,
        style && styleNames[style],
        distillery,
        rating && describeRatingChoice(rating),
        compare && overlapNames[compare],
    ]
        .filter(Boolean)
        .join(', ');
}
