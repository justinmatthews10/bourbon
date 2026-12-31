import { Link, router } from '@inertiajs/react';

import { StashBrowser, type Stash } from '@/components/stash-browser';
import { Button } from '@/components/ui/button';
import { AppLayout } from '@/layouts/app-layout';
import { stashAddress, type Asked } from '@/lib/stash';
import type { FriendProfile } from '@/types/friends';
import type { ShelfState } from '@/types/shelf';

type FriendProps = Omit<Asked, 'path'> & Stash & { profile: OldProfile };

/** Until `FriendHeader` takes its place. */
type OldProfile = Pick<FriendProfile, 'friend' | 'shares' | 'counts'> & { flavors: string[] };

const emptyWords: Record<ShelfState, string> = {
    owned: 'No bottles here yet.',
    tasted: 'No tastings yet.',
    wishlist: 'Their wishlist is empty.',
};

function Profile({ profile: { friend, shares, counts, flavors } }: { profile: OldProfile }) {
    const kept = [!shares.stash && 'stash', !shares.wishlist && 'wishlist'].filter(Boolean).join(' and ');

    return (
        <header className="mb-4">
            <Link href="/friends" className="inline-flex min-h-11 items-center underline">
                All friends
            </Link>
            <h1 className="font-display text-2xl font-medium tracking-wide wrap-anywhere">{friend.name}</h1>
            {friend.username && <p className="text-muted-foreground">@{friend.username}</p>}
            {counts && (
                <p data-testid="friend-counts" className="mt-2">
                    {counts.owned} owned · {counts.tasted} tasted
                </p>
            )}
            {flavors.length > 0 && (
                <p data-testid="friend-flavors" className="mt-1">
                    Flavors in what they rate highest: {flavors.join(', ')}
                </p>
            )}
            {kept && (
                <p data-testid="kept-private" className="mt-3 rounded-lg border-2 bg-panel p-4 wrap-anywhere">
                    {friend.name} keeps their {kept} private.
                </p>
            )}
        </header>
    );
}

/** One tap, beside the other filters. */
function InCommon({ asked }: { asked: Asked }) {
    const on = !!asked.filters.common;
    const address = stashAddress({ ...asked, filters: { ...asked.filters, common: !on } });

    return (
        <Button
            type="button"
            variant={on ? 'default' : 'outline'}
            size="touch"
            aria-pressed={on}
            onClick={() => router.get(address, {}, { preserveState: true, preserveScroll: true })}
        >
            In common
        </Button>
    );
}

export default function FriendShow({ profile, tab, q, filters, ...stash }: FriendProps) {
    const { friend, shares } = profile;
    const canCompare = shares.stash && (q ? filters.state : tab) !== 'wishlist';

    return (
        <AppLayout title={friend.name}>
            <StashBrowser
                asked={{ path: `/friends/${friend.id}`, tab, q, filters }}
                stash={stash}
                whose={{ theirs: true, showsStash: shares.stash }}
                heading={<Profile profile={profile} />}
                extraFilter={canCompare ? (wanted) => <InCommon asked={wanted} /> : undefined}
                empty={
                    <p data-testid="shelf-empty" className="mt-4 rounded-lg border-2 bg-panel p-6">
                        {emptyWords[tab]}
                    </p>
                }
            />
        </AppLayout>
    );
}
