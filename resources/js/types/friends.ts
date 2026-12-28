import type { ShelfState } from '@/types/shelf';

/** Someone who agreed to share with the person looking. The switches stay on the server. */
export interface Friend {
    id: number;
    name: string;
    /** `null` after they removed it. They're still a friend. */
    username: string | null;
}

/** In the friend list. */
export interface ListedFriend extends Friend {
    /** The server's proof that this page showed them, for blocking them. */
    shown: string;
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

/** `/add/{username}` */
export interface AddProps {
    /** `null` when nobody has that username, or one of the two blocked the other. */
    person: FoundPerson | null;
    /** Whether it's their own link. */
    is_me: boolean;
    /** Without a username of their own, they pick one here first. */
    settings: FriendSettings;
}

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

/** `/friends` */
export interface FriendsProps {
    settings: FriendSettings;
    /** The whole address. `null` without a username. */
    share_url: string | null;
    requests: FriendRequest[];
    blocked: BlockedPerson[];
    friends: ListedFriend[];
    feed: Feed;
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

/** What the top of a friend's page says (story 8.4). */
export interface FriendProfile {
    friend: Friend;
    shares: { stash: boolean; wishlist: boolean };
    /** `null` when they keep the stash private. */
    counts: { owned: number; tasted: number } | null;
    /** At most 5, the most used first, from tastings of 4 stars and up. */
    flavors: string[];
}
