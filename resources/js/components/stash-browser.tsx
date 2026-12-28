import { useState, type ReactNode } from 'react';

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
import { Wishlist } from '@/components/wishlist';
import { shelfStates } from '@/lib/shelf';
import {
    countFilters,
    MINE,
    stashAddress,
    type Asked,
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
}

interface StashBrowserProps {
    asked: Asked;
    stash: Stash;
    whose?: Whose;
    /** Above the search. */
    heading: ReactNode;
    /** Another button beside the filters. It gets what's in the search box by now. */
    extraFilter?: (wanted: Asked) => ReactNode;
    /** For a tab with nothing in it. */
    empty: ReactNode;
}

/** Someone's stash with its search, tabs, filters, list or grid, and details: the person's own, or a friend's. */
export function StashBrowser({ asked, stash, whose = MINE, heading, extraFilter, empty }: StashBrowserProps) {
    const { tab, q, filters } = asked;
    const { sort, choices, totals, bourbons, stoppers } = stash;
    const [typed, setTyped] = useState(q);
    const { wanted, sort: nextSort, addsStep } = useWanted(asked, typed);
    const states = shelfStates.filter((state) => totals[state] !== null);
    const filtered = countFilters(filters) > 0;
    const found = bourbons.data;
    const [view, setView] = useStashView();
    const details = useStashDetails(found);
    const wide = useWide();
    const browsing = !q && found.length > 0;
    const onWishlist = tab === 'wishlist';
    const inGrid = browsing && !onWishlist && view === 'grid';
    const shelf = `${whose.theirs ? 'their' : 'your'} shelf`;
    const chooseView = (view: StashView) => {
        setView(view);
        // Only the grid can keep one.
        details.close();
    };

    return (
        <div
            // Not when it leaves one bottle: on its way to the details, the pointer crosses the space between.
            onPointerLeave={() => details.preview(null)}
            className="mx-auto max-w-[720px] lg:grid lg:max-w-none lg:grid-cols-[minmax(0,1fr)_20rem] lg:gap-6"
        >
            <div className="min-w-0">
                {heading}
                {states.some((state) => totals[state] !== 0) && (
                    <SearchBox
                        label={`Search ${shelf}`}
                        q={q}
                        address={(q) => stashAddress({ ...wanted, q })}
                        onType={setTyped}
                        addsStep={addsStep}
                    />
                )}
                {!q && states.length > 0 && (
                    <StashTabs
                        label={whose.theirs ? 'Their shelf' : 'Your shelf'}
                        shown={tab}
                        wanted={wanted}
                        totals={totals}
                    />
                )}
                {(q || filtered || found.length > 0) && (
                    <StashFilters
                        asked={wanted}
                        choices={choices}
                        whose={whose}
                        states={states}
                        count={<MatchCount asked={asked} wanted={wanted} total={bourbons.total} whose={whose} />}
                    >
                        {extraFilter?.(wanted)}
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
                    <Wishlist bourbons={found} whose={whose} onPreview={details.preview} />
                ) : browsing ? (
                    <StashList
                        bourbons={found}
                        stoppers={stoppers}
                        whose={whose}
                        alwaysFinished={filters.status === 'finished'}
                        onPreview={details.preview}
                    />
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
                />
            </div>
            {browsing && wide && <DockedDetails details={details} stoppers={stoppers} canKeep={inGrid} whose={whose} />}
            {inGrid && !wide && details.kept && (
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
