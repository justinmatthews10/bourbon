import type { Product, Style } from '@/types';
import type { ShelfState } from '@/types/shelf';

/** Someone who agreed to share with the person looking. The switches stay on the server. */
export interface Friend {
    id: number;
    name: string;
    /** `null` after they removed it. They're still a friend. */
    username: string | null;
}

/** The person's own username, and what their friends see (story 8.1). */
export interface FriendSettings {
    /** `null` means nobody can find or ask them. */
    username: string | null;
    shares_stash: boolean;
    shares_wishlist: boolean;
    shares_notes: boolean;
}

/** Someone who asked the person and waits for an answer. */
export interface FriendRequest {
    /** The request's, for the address that answers it. */
    id: number;
    /** Whoever asked, for blocking them. */
    person_id: number;
    name: string;
    username: string | null;
    /** The server's proof that this page showed them, for blocking them. */
    shown: string;
}

export interface BlockedPerson {
    /** The block's, for the address that undoes it. */
    id: number;
    username: string | null;
}

/** How things stand with someone found by username. A declined request still says `requested`. */
export type Standing = 'none' | 'requested' | 'asked_me' | 'friends';

/** What search and share links show of someone: never a name. Asking them is done by username. */
export interface FoundPerson {
    username: string;
    standing: Standing;
    /** For taking it back or accepting it. `null` without one. */
    request: number | null;
}

/** `/friends/find` */
export interface FindProps {
    q: string;
    /** At most 10. */
    found: FoundPerson[];
}

/**
 * Someone the person asked, who hasn't said yes (story 8.8). One who said no is in the same list, in the same place and
 * with the same data: nothing here may tell the two apart.
 */
export interface SentRequest {
    /** The request's, for taking it back. */
    id: number;
    /** `null` after they removed it. */
    username: string | null;
}

/** `/add/{username}` */
export interface AddProps {
    /** `null` when nobody has that username, or one of the two blocked the other. */
    person: FoundPerson | null;
    /** Whether it's their own link. */
    is_me: boolean;
    /** Without a username of their own, they pick one here first. */
    settings: FriendSettings;
}

/** What the person looking has to do with a friend's whiskey: it's on their wishlist, or they own it. */
export type Mark = 'want' | 'own';

/** `want`: the friend owns it, and I want it. `new`: not on my shelf at all. `both`: we both own it (src/friends/compare.rs). */
export type Overlap = 'want' | 'new' | 'both';

export interface MarkedWhiskey {
    product: Product;
    mark: Mark | null;
}

/** One friend on the Friends page (story 8.7). */
export interface FriendCard extends Friend {
    /** `null` when they keep the stash private. */
    owned: number | null;
    /** On their wishlist. `null` when they keep it private. */
    wished: number | null;
    /** At most 4, the newest first: what they own, or their wishlist if that's all they share. */
    bottles: MarkedWhiskey[];
    /** How many more there are of those. */
    more: number;
    /** What there is to find for the person looking. `null` without anything. */
    hint: { kind: 'want' | 'new'; count: number } | null;
}

/** `/friends/sharing` (story 8.9) */
export interface SharingProps {
    settings: FriendSettings;
    blocked: BlockedPerson[];
}

/** One friend on a whiskey's page (story 8.6). */
export interface FriendOnBourbon {
    friend: Friend;
    state: ShelfState;
    /** Their latest. `null` without one. */
    stars: string | null;
    /** What they wrote with that rating, if they share it. */
    note: { nose: string | null; palate: string | null; finish: string | null } | null;
}

/** The top of every page about one friend. */
export interface FriendProfile {
    friend: Friend;
    shares: { stash: boolean; wishlist: boolean };
    /** `null` when they keep the stash private. */
    counts: { owned: number; tasted: number } | null;
    /** On their wishlist. `null` when they keep it private. */
    wished: number | null;
    /** The server's proof that this page showed them, for blocking them. `null` on the person's own preview. */
    shown: string | null;
}

/** What a friend wrote with their latest rating. */
export interface FriendNote {
    nose: string | null;
    palate: string | null;
    finish: string | null;
}

/** The first of a list, and how many didn't fit. */
export interface Some<Item> {
    whiskeys: Item[];
    more: number;
}

/** One on "You and Robin". */
export interface TogetherWhiskey {
    product: Product;
    /** Of whoever has it. */
    sealed: number;
    open: number;
    /** The friend's latest. `null` without one, or when it's about something of mine. */
    stars: string | null;
}

/** Without the number of bottles, which only "They have, you want" says. */
export interface Favorite {
    product: Product;
    /** Their latest. */
    stars: string;
}

export interface BothRated {
    product: Product;
    /** The latest of each. */
    mine: string;
    theirs: string;
}

/** `/friends/{friend}/together` (story 8.11). A list is `null` when it needs something the friend keeps private. */
export interface TogetherProps {
    profile: FriendProfile;
    /** They have, you want. */
    you_want: Some<TogetherWhiskey> | null;
    /** You have a sealed or open bottle, they want. */
    they_want: Some<TogetherWhiskey> | null;
    /** Furthest apart first, then by name. */
    both_rated: Some<BothRated> | null;
    /** Their latest is 4 stars or more, and it isn't on my shelf. */
    favorites: Some<Favorite> | null;
}

/** All of them count whiskeys, never bottles. */
export interface FriendStats {
    /** Of whiskeys whose latest rating is 4 stars or more: the flavors of that rating. The most used first. */
    flavors: { name: string; whiskeys: number }[];
    /** How many flavors didn't fit. */
    more_flavors: number;
    /** A whiskey with several styles counts in each. */
    styles: { style: Style; whiskeys: number }[];
    /** Common, Uncommon, Rare, Epic, Legendary. */
    rarities: [number, number, number, number, number];
    distilleries: { name: string; whiskeys: number }[];
    /** How many distilleries didn't fit. */
    more_distilleries: number;
    /** Whiskeys that were bought in, or whose maker isn't known. Not ranked. `null` without any. */
    bought_in: number | null;
}

/** `/friends/{friend}/stats` (story 8.12) */
export interface StatsProps {
    profile: FriendProfile;
    /** `null` when they keep the stash private. */
    stats: FriendStats | null;
}

export interface NewsWhiskey extends MarkedWhiskey {
    /** Of a rating entered that day. `null` without one. */
    stars: string | null;
    /** Only if they tasted it on another day than the line's. */
    tasted_on: string | null;
}

/** What one friend did with one whiskey, or with several of the same kind, on one day (story 8.13). */
export interface NewsLine {
    /** Tells lines apart, and stays the same for the same line. */
    key: string;
    friend: Friend;
    /** The day it was entered, in UTC: `2026-05-20`. */
    day: string;
    /** Found beats added, and added beats rated, when it's all about one whiskey. */
    kind: 'added' | 'found' | 'rated' | 'wished';
    /** One, or for `added` and `wished` everything of that day. */
    whiskeys: NewsWhiskey[];
}

/** `/friends/news`. Newest first. */
export interface NewsProps {
    lines: NewsLine[];
    page: number;
    last_page: number;
}

// What follows goes away with the page parts that still use it. Each lane deletes its own.

// Lane 1, with components/friend-list.tsx.

/** In the friend list. */
export interface ListedFriend extends Friend {
    /** The server's proof that this page showed them, for blocking them. */
    shown: string;
}

/** `/friends` */
export interface FriendsProps {
    settings: FriendSettings;
    /** The whole address. `null` without a username. */
    share_url: string | null;
    requests: FriendRequest[];
    /** Becomes `FriendCard[]`. */
    friends: ListedFriend[];
    /** A few lines. */
    latest: NewsLine[];
    /** Moves to `SharingProps`. */
    blocked: BlockedPerson[];
}

// Lane 4, with components/friends-feed.tsx.

export interface FeedWhiskey {
    id: number;
    name: string;
}

/** What one friend did, or everything of one kind they added on one day. */
export type FeedLine = {
    /** Tells lines apart, and stays the same for the same line. */
    key: string;
    friend: Friend;
    /** The day it was entered, in UTC: `2026-05-20`. */
    day: string;
} & (
    | {
          kind: 'rated';
          whiskey: FeedWhiskey;
          stars: string;
          /** Only if it isn't the line's own day. */
          tasted_on: string | null;
      }
    | { kind: 'added'; bottles: number; whiskeys: FeedWhiskey[] }
    | { kind: 'wished'; whiskeys: FeedWhiskey[] }
    | { kind: 'found'; whiskey: FeedWhiskey }
);

/** Newest first. */
export interface Feed {
    lines: FeedLine[];
    page: number;
    last_page: number;
}
