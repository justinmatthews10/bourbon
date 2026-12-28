import { Link, router } from '@inertiajs/react';
import { useState } from 'react';

import { MatchCount } from '@/components/match-count';
import { PageLinks } from '@/components/page-links';
import { SearchBox } from '@/components/search-box';
import { DetailsSheet, DockedDetails } from '@/components/stash-details';
import { NoneLeft, StashFilters, StashTabs } from '@/components/stash-filters';
import { StashGrid } from '@/components/stash-grid';
import { StashList } from '@/components/stash-list';
import { StashSearchResults } from '@/components/stash-search-results';
import { StashSort } from '@/components/stash-sort';
import { StashViewSwitch } from '@/components/stash-view-switch';
import { Button } from '@/components/ui/button';
import { Wishlist } from '@/components/wishlist';
import { AppLayout } from '@/layouts/app-layout';
import { countFilters, stashAddress, type Asked, type Choices, type Sort, type StashBourbon } from '@/lib/stash';
import { useStashDetails } from '@/lib/stash-details';
import { useStashView, type StashView } from '@/lib/stash-view';
import { useWanted } from '@/lib/stash-wanted';
import { useWide } from '@/lib/wide';
import type { FriendProfile } from '@/types/friends';
import type { ShelfState } from '@/types/shelf';

interface FriendProps extends Omit<Asked, 'path'> {
    profile: FriendProfile;
    /** `name` if the person's own choice goes by something this friend keeps private. */
    sort: Sort;
    choices: Choices;
    /** `null` for what they keep private. */
    totals: Record<ShelfState, number | null>;
    bourbons: { data: StashBourbon[]; total: number; current_page: number; last_page: number };
}

const states = ['owned', 'tasted', 'wishlist'] as const;

const emptyWords: Record<ShelfState, string> = {
    owned: 'No bottles here yet.',
    tasted: 'No tastings yet.',
    wishlist: 'Their wishlist is empty.',
};

function Profile({ profile: { friend, shares, counts, flavors } }: { profile: FriendProfile }) {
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

export default function FriendShow({ profile, tab, q, filters, sort, choices, totals, bourbons }: FriendProps) {
    const { friend, shares } = profile;
    const whose = { theirs: true, showsStash: shares.stash };
    const asked = { path: `/friends/${friend.id}`, tab, q, filters };
    const [typed, setTyped] = useState(q);
    const { wanted, sort: nextSort, addsStep } = useWanted(asked, typed);
    const shared = states.filter((state) => totals[state] !== null);
    const hasAny = shared.some((state) => totals[state] !== 0);
    const filtered = countFilters(filters) > 0;
    const found = bourbons.data;
    const [view, setView] = useStashView();
    const details = useStashDetails(found);
    const wide = useWide();
    const browsing = !q && found.length > 0;
    const onWishlist = tab === 'wishlist';
    const chooseView = (view: StashView) => {
        setView(view);
        // Only the grid can keep one.
        details.close();
    };
    const inGrid = browsing && !onWishlist && view === 'grid';
    const canCompare = shares.stash && (q ? filters.state : tab) !== 'wishlist';

    return (
        <AppLayout title={friend.name}>
            <div
                // Not when it leaves one bottle: on its way to the details, the pointer crosses the space between.
                onPointerLeave={() => details.preview(null)}
                className="mx-auto max-w-[720px] lg:grid lg:max-w-none lg:grid-cols-[minmax(0,1fr)_20rem] lg:gap-6"
            >
                <div className="min-w-0">
                    <Profile profile={profile} />
                    {hasAny && (
                        <SearchBox
                            label="Search their shelf"
                            q={q}
                            address={(q) => stashAddress({ ...wanted, q })}
                            onType={setTyped}
                            addsStep={addsStep}
                        />
                    )}
                    {!q && shared.length > 0 && (
                        <StashTabs label="Their shelf" shown={tab} wanted={wanted} totals={totals} />
                    )}
                    {(q || filtered || found.length > 0) && (
                        <StashFilters
                            asked={wanted}
                            choices={choices}
                            whose={whose}
                            states={shared}
                            count={<MatchCount asked={asked} wanted={wanted} total={bourbons.total} whose={whose} />}
                        >
                            {canCompare && <InCommon asked={wanted} />}
                            {/* A search is always a plain list with the best match first. */}
                            {!q && (
                                <>
                                    <StashSort asked={wanted} sort={nextSort ?? sort} whose={whose} />
                                    {!onWishlist && <StashViewSwitch view={view} onChoose={chooseView} />}
                                </>
                            )}
                        </StashFilters>
                    )}
                    {q ? (
                        <StashSearchResults asked={asked} wanted={wanted} bourbons={found} whose={whose} />
                    ) : inGrid ? (
                        <StashGrid bourbons={found} details={details} whose={whose} />
                    ) : browsing && onWishlist ? (
                        <Wishlist bourbons={found} whose={whose} onPreview={details.preview} />
                    ) : browsing ? (
                        <StashList bourbons={found} whose={whose} onPreview={details.preview} />
                    ) : filtered ? (
                        <NoneLeft />
                    ) : (
                        shared.length > 0 && (
                            <p data-testid="shelf-empty" className="mt-4 rounded-lg border-2 bg-panel p-6">
                                {emptyWords[tab]}
                            </p>
                        )
                    )}
                    <PageLinks
                        label="Pages of their shelf"
                        page={bourbons.current_page}
                        last={bourbons.last_page}
                        address={(page) => stashAddress(wanted, page)}
                    />
                </div>
                {browsing && wide && <DockedDetails details={details} withActions={false} whose={whose} />}
                {inGrid && !wide && details.kept && (
                    <DetailsSheet key={details.kept.id} bourbon={details.kept} whose={whose} onClose={details.close} />
                )}
            </div>
        </AppLayout>
    );
}
