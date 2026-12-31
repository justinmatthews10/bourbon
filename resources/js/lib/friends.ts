import type { Mark } from '@/types/friends';

/** For short places, such as a tab: "Robin". */
export const firstName = (name: string) => name.trim().split(/\s+/)[0];

/** "Robin’s". */
export const firstNamePossessive = (name: string) => `${firstName(name)}’s`;

/** What a mark on a bottle means. */
export const markWords: Record<Mark, string> = { want: 'On your wishlist', own: 'You own it' };
