import { Link } from '@inertiajs/react';

import { PageLinks } from '@/components/page-links';
import { SearchBox } from '@/components/search-box';
import { StashList } from '@/components/stash-list';
import { StashSearchResults } from '@/components/stash-search-results';
import { Button } from '@/components/ui/button';
import { AppLayout } from '@/layouts/app-layout';
import { stateNames } from '@/lib/shelf';
import { meansFinished, stashAddress, type Asked, type StashBourbon } from '@/lib/stash';
import type { ShelfState } from '@/types/shelf';

interface ShelfProps extends Asked {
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

function Tabs({ asked, totals }: { asked: Asked; totals: ShelfProps['totals'] }) {
    return (
        <nav aria-label="Your shelf" className="mt-4 flex border-b">
            {states.map((state) => (
                <Link
                    key={state}
                    href={stashAddress({ ...asked, tab: state })}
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

function describeMatches({ q, bourbons }: ShelfProps) {
    if (bourbons.total === 0) return `Nothing on your shelf matches "${q}".`;
    const matches = bourbons.total === 1 ? '1 bourbon matches' : `${bourbons.total} bourbons match`;

    return `${matches} "${q}"${meansFinished(q) ? ', finished bottles included' : ''}`;
}

export default function ShelfIndex(props: ShelfProps) {
    const { tab, q, totals, bourbons } = props;
    const asked = { tab, q };
    const isEmpty = states.every((state) => totals[state] === 0);

    return (
        <AppLayout title="Your stash">
            <div className="mx-auto max-w-[720px]">
                <div className="mb-4 flex min-h-11 flex-wrap items-center justify-between gap-2">
                    <h1 className="font-display text-2xl font-medium tracking-wide">Your stash</h1>
                    {bourbons.data.length > 0 && (
                        <Button asChild size="touch">
                            <Link href="/catalog">{tab === 'wishlist' && !q ? 'Add to wishlist' : 'Add bottle'}</Link>
                        </Button>
                    )}
                </div>
                {!isEmpty && (
                    <SearchBox label="Search your shelf" q={q} address={(q) => stashAddress({ ...asked, q })} />
                )}
                {/* Always there, so a screen reader notices when its words change. */}
                <p role="status" data-testid="match-count" className="mt-3 text-sm wrap-anywhere text-muted-foreground">
                    {q && describeMatches(props)}
                </p>
                {q ? (
                    <StashSearchResults asked={asked} bourbons={bourbons.data} />
                ) : (
                    <>
                        <Tabs asked={asked} totals={totals} />
                        {bourbons.data.length === 0 ? <Empty tab={tab} /> : <StashList bourbons={bourbons.data} />}
                    </>
                )}
                <PageLinks
                    label="Pages of your shelf"
                    page={bourbons.current_page}
                    last={bourbons.last_page}
                    address={(page) => stashAddress(asked, page)}
                />
            </div>
        </AppLayout>
    );
}
