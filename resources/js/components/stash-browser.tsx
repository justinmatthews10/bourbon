import { useState, type ReactNode } from 'react';

import { MatchCount } from '@/components/match-count';
import { PageLinks } from '@/components/page-links';
import { SearchBox } from '@/components/search-box';
import { DetailsSheet, DockedDetails } from '@/components/stash-details';
import { NoneLeft, StashFilters, StashTabs } from '@/components/stash-filters';
import { FriendControls } from '@/components/stash-friend-controls';
import { FriendList, FriendWishlist } from '@/components/stash-friend-list';
import { StashGrid } from '@/components/stash-grid';
import { StashList } from '@/components/stash-list';
import { StashSearchResults } from '@/components/stash-search-results';
import { StashSort } from '@/components/stash-sort';
import { StashViewSwitch } from '@/components/stash-view-switch';
import { Wishlist } from '@/components/wishlist';
import { shelfStates } from '@/lib/shelf';
import {
    countFilters,
    MINE,
    stashAddress,
    type Asked,
    type Chips,
    type Choices,
    type Sort,
    type StashBourbon,
    type Whose,
} from '@/lib/stash';
import { useStashDetails } from '@/lib/stash-details';
import { useStashView, type StashView } from '@/lib/stash-view';
import { useWanted } from '@/lib/stash-wanted';
import type { Stoppers } from '@/lib/stoppers';
import { useWide } from '@/lib/wide';
import type { ShelfState } from '@/types/shelf';

/** What the server sends for anyone's stash. */
export interface Stash {
    /** `name` if the person's own choice goes by something a friend keeps private. */
    sort: Sort;
    choices: Choices;
    /** `null` for what a friend keeps private. */
    totals: Record<ShelfState, number | null>;
    bourbons: { data: StashBourbon[]; total: number; current_page: number; last_page: number };
    stoppers: Stoppers;
    /** Only on a friend's page. */
    chips?: Chips;
    /** Only on a friend's page: what the details show, if it isn't in `bourbons`. */
    in_details?: StashBourbon | null;
}

interface StashBrowserProps {
    asked: Asked;
    stash: Stash;
    whose?: Whose;
    /** Above the search. */
    heading: ReactNode;
    /** For a tab with nothing in it. */
    empty: ReactNode;
}

/** Someone's stash with its search, tabs, filters, list or grid, and details: the person's own, or a friend's. */
export function StashBrowser({ asked, stash, whose = MINE, heading, empty }: StashBrowserProps) {
    const { tab, q, filters } = asked;
    const { sort, choices, totals, bourbons, stoppers, chips, in_details: elsewhere } = stash;
    const [typed, setTyped] = useState(q);
    const { wanted, sort: nextSort, addsStep } = useWanted(asked, typed);
    const states = shelfStates.filter((state) => totals[state] !== null);
    const filtered = countFilters(filters) > 0;
    const found = bourbons.data;
    const [view, setView] = useStashView();
    const details = useStashDetails(found, elsewhere);
    const wide = useWide();
    const browsing = !q && found.length > 0;
    const onWishlist = tab === 'wishlist';
    // In a friend's stash they stay, also when a chip leaves nothing in the list.
    const showsDetails = browsing || (!q && !!details.shown);
    const canKeep = showsDetails && !onWishlist && view === 'grid';
    const inGrid = browsing && canKeep;
    const shelf = `${whose.theirs ? 'their' : 'your'} shelf`;
    const chooseView = (view: StashView) => {
        setView(view);
        // Only the grid can keep one.
        details.close();
    };

    const canFilter = !!q || filtered || found.length > 0;
    const count = <MatchCount asked={asked} wanted={wanted} total={bourbons.total} whose={whose} />;
    // A search is always a plain list with the best match first. The preview changes nothing, and the order would be kept.
    const arranged = !q && (!onWishlist || !whose.preview) && (
        <>
            {!whose.preview && <StashSort asked={wanted} sort={nextSort ?? sort} whose={whose} />}
            {!onWishlist && <StashViewSwitch view={view} onChoose={chooseView} />}
        </>
    );

    return (
        <div
            // Not when it leaves one bottle: on its way to the details, the pointer crosses the space between.
            onPointerLeave={() => details.preview(null)}
            className="mx-auto max-w-[720px] lg:grid lg:max-w-none lg:grid-cols-[minmax(0,1fr)_20rem] lg:gap-6"
        >
            <div className="min-w-0">
                {heading}
                {whose.theirs ? (
                    <FriendControls
                        shown={tab}
                        q={q}
                        wanted={wanted}
                        whose={whose}
                        choices={choices}
                        chips={chips}
                        totals={totals}
                        states={states}
                        onType={setTyped}
                        addsStep={addsStep}
                        canFilter={canFilter}
                        count={count}
                    >
                        {arranged}
                    </FriendControls>
                ) : (
                    <>
                        {states.some((state) => totals[state] !== 0) && (
                            <SearchBox
                                label="Search your shelf"
                                q={q}
                                address={(q) => stashAddress({ ...wanted, q })}
                                onType={setTyped}
                                addsStep={addsStep}
                            />
                        )}
                        {!q && <StashTabs label="Your shelf" shown={tab} wanted={wanted} totals={totals} />}
                        {canFilter && (
                            <StashFilters asked={wanted} choices={choices} count={count}>
                                {arranged}
                            </StashFilters>
                        )}
                    </>
                )}
                {q ? (
                    <StashSearchResults
                        asked={asked}
                        wanted={wanted}
                        bourbons={found}
                        stoppers={stoppers}
                        whose={whose}
                    />
                ) : inGrid ? (
                    <StashGrid bourbons={found} stoppers={stoppers} details={details} whose={whose} />
                ) : browsing && onWishlist ? (
                    whose.theirs ? (
                        <FriendWishlist bourbons={found} whose={whose} onPreview={details.preview} />
                    ) : (
                        <Wishlist bourbons={found} onPreview={details.preview} />
                    )
                ) : browsing ? (
                    whose.theirs ? (
                        <FriendList bourbons={found} stoppers={stoppers} whose={whose} onPreview={details.preview} />
                    ) : (
                        <StashList
                            bourbons={found}
                            stoppers={stoppers}
                            alwaysFinished={filters.status === 'finished'}
                            onPreview={details.preview}
                        />
                    )
                ) : filtered ? (
                    <NoneLeft />
                ) : (
                    states.length > 0 && empty
                )}
                <PageLinks
                    label={`Pages of ${shelf}`}
                    page={bourbons.current_page}
                    last={bourbons.last_page}
                    address={(page) => stashAddress(wanted, page)}
                    // The end of a list is far from its start, but a grid fits on the screen.
                    preserveScroll={whose.theirs && inGrid}
                    preserveState={whose.theirs}
                />
            </div>
            {showsDetails && wide && (
                <DockedDetails details={details} stoppers={stoppers} canKeep={canKeep} whose={whose} />
            )}
            {canKeep && !wide && details.kept && (
                <DetailsSheet
                    key={details.kept.id}
                    bourbon={details.kept}
                    stoppers={stoppers}
                    whose={whose}
                    onClose={details.close}
                />
            )}
        </div>
    );
}
