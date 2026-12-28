import type { ComponentType } from 'react';

import type { BlockedPerson, Friend } from '@/types/friends';

/** The friends, and whoever is blocked (story 8.3). */
export const FriendList: ComponentType<{ friends: Friend[]; blocked: BlockedPerson[] }> = () => null;
