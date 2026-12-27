import { Link } from '@inertiajs/react';
import { useState } from 'react';

import { MatchCount } from '@/components/match-count';
import { PageLinks } from '@/components/page-links';
import { SearchBox } from '@/components/search-box';
import { DetailsSheet, DockedDetails } from '@/components/stash-details';
import { StashFilters } from '@/components/stash-filters';
import { StashGrid } from '@/components/stash-grid';
import { StashList } from '@/components/stash-list';
import { StashSearchResults } from '@/components/stash-search-results';
import { StashSort } from '@/components/stash-sort';
import { StashViewSwitch } from '@/components/stash-view-switch';
import { Button } from '@/components/ui/button';
import { AppLayout } from '@/layouts/app-layout';
import { stateNames } from '@/lib/shelf';
import { countFilters, stashAddress, type Asked, type Choices, type Sort, type StashBourbon } from '@/lib/stash';
import { Wishlist } from '@/components/wishlist';
import { useStashDetails } from '@/lib/stash-details';
import { useWanted } from '@/lib/stash-wanted';
import { useStashView, type StashView } from '@/lib/stash-view';
import { useWide } from '@/lib/wide';
import type { ShelfState } from '@/types/shelf';

interface ShelfProps extends Asked {
    sort: Sort;
    choices: Choices;
    totals: Record<ShelfState, number>;
    bourbons: { data: StashBourbon[]; total: number; current_page: number; last_page: number };
}

const states = ['owned', 'tasted', 'wishlist'] as const;

const emptyWords: Record<ShelfState, { title: string; text: string; button: string }> = {
    owned: { title: 'Your stash is empty.', text: 'Add the first bottle you own.', button: 'Add bottle' },
    tasted: { title: 'No tastings yet.', text: 'Rate a pour to start your notes.', button: 'Rate a pour' },
    wishlist: {
        title: 'Your wishlist is empty.',
        text: "Add a bourbon you're looking for and it'll wait here.",
        button: 'Add to wishlist',
    },
};

function Tabs({ asked, wanted, totals }: { asked: Asked; wanted: Asked; totals: ShelfProps['totals'] }) {
    return (
        <nav aria-label="Your shelf" className="mt-4 flex border-b">
            {states.map((state) => (
                <Link
                    key={state}
                    href={stashAddress({ ...wanted, tab: state })}
                    aria-current={state === asked.tab ? 'page' : undefined}
                    className="flex min-h-11 flex-1 items-center justify-center gap-1 border-b-4 border-transparent px-1 text-sm focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-ring aria-[current]:border-trim aria-[current]:font-medium sm:flex-none sm:px-4 sm:text-base"
                >
                    {stateNames[state]} <span className="text-muted-foreground">({totals[state]})</span>
                </Link>
            ))}
        </nav>
    );
}

function Empty({ tab }: { tab: ShelfState }) {
    const { title, text, button } = emptyWords[tab];

    return (
        <section data-testid="shelf-empty" className="mt-4 rounded-lg border-2 border-trim bg-panel p-8 text-center">
            <h2 className="text-lg font-medium">{title}</h2>
            <p className="mt-2">{text}</p>
            <Button asChild size="touch" className="mt-4">
                <Link href={tab === 'tasted' ? '/catalog?rate=true' : '/catalog'}>{button}</Link>
            </Button>
        </section>
    );
}

function NoneLeft() {
    return (
        <p data-testid="none-left" className="mt-4 rounded-lg border-2 bg-panel p-6">
            Try fewer filters, or look under another tab.
        </p>
    );
}

export default function ShelfIndex({ tab, q, filters, sort, choices, totals, bourbons }: ShelfProps) {
    const asked = { tab, q, filters };
    const [typed, setTyped] = useState(q);
    const { wanted, sort: nextSort, addsStep } = useWanted(asked, typed);
    const filtered = countFilters(filters) > 0;
    const isEmpty = states.every((state) => totals[state] === 0);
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

    return (
        <AppLayout title="Your stash">
            <div
                // Not when it leaves one bottle: on its way to the details, the pointer crosses the space between.
                onPointerLeave={() => details.preview(null)}
                className="mx-auto max-w-[720px] lg:grid lg:max-w-none lg:grid-cols-[minmax(0,1fr)_20rem] lg:gap-6"
            >
                <div className="min-w-0">
                    <div className="mb-4 flex min-h-11 flex-wrap items-center justify-between gap-2">
                        <h1 className="font-display text-2xl font-medium tracking-wide">Your stash</h1>
                        {!isEmpty && (
                            <Button asChild size="touch">
                                <Link href="/catalog">
                                    {tab === 'wishlist' && !q ? 'Add to wishlist' : 'Add bottle'}
                                </Link>
                            </Button>
                        )}
                    </div>
                    {!isEmpty && (
                        <SearchBox
                            label="Search your shelf"
                            q={q}
                            address={(q) => stashAddress({ ...wanted, q })}
                            onType={setTyped}
                            addsStep={addsStep}
                        />
                    )}
                    {!q && <Tabs asked={asked} wanted={wanted} totals={totals} />}
                    {(q || filtered || found.length > 0) && (
                        <StashFilters
                            asked={wanted}
                            choices={choices}
                            count={<MatchCount asked={asked} wanted={wanted} total={bourbons.total} />}
                        >
                            {/* A search is always a plain list with the best match first. */}
                            {!q && (
                                <>
                                    <StashSort asked={wanted} sort={nextSort ?? sort} />
                                    {!onWishlist && <StashViewSwitch view={view} onChoose={chooseView} />}
                                </>
                            )}
                        </StashFilters>
                    )}
                    {q ? (
                        <StashSearchResults asked={asked} wanted={wanted} bourbons={found} />
                    ) : inGrid ? (
                        <StashGrid bourbons={found} details={details} />
                    ) : browsing && onWishlist ? (
                        <Wishlist bourbons={found} onPreview={details.preview} />
                    ) : browsing ? (
                        <StashList
                            bourbons={found}
                            alwaysFinished={filters.status === 'finished'}
                            onPreview={details.preview}
                        />
                    ) : filtered ? (
                        <NoneLeft />
                    ) : (
                        <Empty tab={tab} />
                    )}
                    <PageLinks
                        label="Pages of your shelf"
                        page={bourbons.current_page}
                        last={bourbons.last_page}
                        address={(page) => stashAddress(wanted, page)}
                    />
                </div>
                {browsing && wide && <DockedDetails details={details} withActions={inGrid} />}
                {inGrid && !wide && details.kept && (
                    <DetailsSheet key={details.kept.id} bourbon={details.kept} onClose={details.close} />
                )}
            </div>
        </AppLayout>
    );
}
