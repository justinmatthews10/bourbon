import type { ReactNode } from 'react';

import { StashBrowser, type Stash } from '@/components/stash-browser';
import { firstName } from '@/lib/friends';
import { ofFriend, totalsOf, type Asked } from '@/lib/stash';
import type { FriendProfile } from '@/types/friends';
import type { StashTab } from '@/types/shelf';

/** Friends have no Finished tab. */
const emptyWords: Partial<Record<StashTab, string>> = {
    owned: 'No bottles here yet.',
    tasted: 'No tastings yet.',
    wishlist: 'Their wishlist is empty.',
};

interface FriendStashProps extends Asked, Omit<Stash, 'totals'> {
    profile: FriendProfile;
    /** Above what they keep private. */
    top: ReactNode;
    preview?: boolean;
}

/** What a friend shares of their stash and wishlist. On one's own preview, what one's friends get. */
export function FriendStash({ profile, top, preview, path, tab, q, filters, ...stash }: FriendStashProps) {
    const { friend, shares } = profile;
    const kept = [!shares.stash && 'stash', !shares.wishlist && 'wishlist'].filter(Boolean).join(' and ');

    return (
        <StashBrowser
            asked={{ path, tab, q, filters }}
            stash={{ ...stash, totals: totalsOf(profile) }}
            whose={ofFriend(profile, preview)}
            heading={
                <>
                    {top}
                    {kept && (
                        <p data-testid="kept-private" className="mt-3 wrap-anywhere text-muted-foreground">
                            {firstName(friend.name)} keeps their {kept} private.
                        </p>
                    )}
                </>
            }
            empty={
                <p data-testid="shelf-empty" className="mt-3 rounded-lg border-2 bg-panel p-6">
                    {emptyWords[tab]}
                </p>
            }
        />
    );
}
