import { Form, Link } from '@inertiajs/react';

import { MoveButton } from '@/components/bottle-moves';
import { PageLinks } from '@/components/page-links';
import { describeStars } from '@/components/stars';
import { Button } from '@/components/ui/button';
import { AppLayout } from '@/layouts/app-layout';
import { addAddress, describeBottles, stateNames } from '@/lib/shelf';
import type { ShelfLine, ShelfState } from '@/types/shelf';

interface Bourbon extends ShelfLine {
    id: number;
    name: string;
    brand: string;
    /** Their latest. `null` without one. */
    my_rating: string | null;
}

interface ShelfProps {
    tab: ShelfState;
    totals: Record<ShelfState, number>;
    bourbons: { data: Bourbon[]; current_page: number; last_page: number };
}

const states = ['owned', 'tasted', 'wishlist'] as const;

const address = (tab: ShelfState, page = 1) => {
    const query = new URLSearchParams({
        ...(tab !== 'owned' && { tab }),
        ...(page > 1 && { page: String(page) }),
    }).toString();

    return query ? `/shelf?${query}` : '/shelf';
};

const emptyWords: Record<ShelfState, { title: string; text: string; button: string }> = {
    owned: { title: 'Your stash is empty.', text: 'Add the first bottle you own.', button: 'Add bottle' },
    tasted: { title: 'No tastings yet.', text: 'Rate a pour to start your notes.', button: 'Rate a pour' },
    wishlist: {
        title: 'Your wishlist is empty.',
        text: "Add a bourbon you're looking for and it'll wait here.",
        button: 'Add to wishlist',
    },
};

function Tabs({ tab, totals }: { tab: ShelfState; totals: ShelfProps['totals'] }) {
    return (
        <nav aria-label="Your shelf" className="mt-4 flex border-b">
            {states.map((state) => (
                <Link
                    key={state}
                    href={address(state)}
                    aria-current={state === tab ? 'page' : undefined}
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
                <Link href="/catalog">{button}</Link>
            </Button>
        </section>
    );
}

function MarkTasted({ bourbon }: { bourbon: Bourbon }) {
    return (
        <Form action={`/catalog/${bourbon.id}/shelf`} method="post" options={{ preserveScroll: true }}>
            {({ processing }) => (
                <>
                    <input type="hidden" name="shown" value={bourbon.state} />
                    <input type="hidden" name="state" value="tasted" />
                    <input type="hidden" name="stay" value="true" />
                    <Button
                        type="submit"
                        variant="outline"
                        size="touch"
                        disabled={processing}
                        aria-label={`Mark as tasted: ${bourbon.name}`}
                    >
                        Mark as tasted
                    </Button>
                </>
            )}
        </Form>
    );
}

function Row({ bourbon }: { bourbon: Bourbon }) {
    const { id, name, brand, state, my_rating: rating, next_to_open: toOpen, next_to_finish: toFinish } = bourbon;
    const bottles = describeBottles(bourbon);
    const addLabel = state === 'wishlist' ? 'Found it' : 'Add bottle';

    return (
        <li
            data-testid="shelf-row"
            className="flex flex-wrap items-center justify-between gap-x-4 gap-y-2 border-b p-4 last:border-b-0"
        >
            <div className="min-w-0 grow basis-60">
                <Link
                    href={`/catalog/${id}`}
                    className="inline-flex min-h-11 max-w-full items-center font-medium underline"
                >
                    <span className="min-w-0 wrap-anywhere">{name}</span>
                </Link>
                {brand !== name && <p className="text-sm wrap-anywhere text-muted-foreground">{brand}</p>}
                {bottles && <p data-testid="bottle-counts">{bottles}</p>}
                {rating && (
                    <p data-testid="my-rating" className="text-sm">
                        Your rating: {describeStars(rating)}
                    </p>
                )}
            </div>
            <div className="flex flex-wrap gap-2">
                {toOpen && (
                    <MoveButton
                        key={`open-${toOpen}`}
                        bottle={toOpen}
                        to="open"
                        several={bourbon.sealed > 1}
                        name={name}
                    />
                )}
                {toFinish && (
                    <MoveButton
                        key={`finish-${toFinish}`}
                        bottle={toFinish}
                        to="finished"
                        several={bourbon.open > 1}
                        name={name}
                    />
                )}
                {state !== 'owned' && (
                    <Button asChild variant="outline" size="touch">
                        <Link href={addAddress(id, 'owned')} aria-label={`${addLabel}: ${name}`}>
                            {addLabel}
                        </Link>
                    </Button>
                )}
                {state === 'wishlist' && <MarkTasted bourbon={bourbon} />}
            </div>
        </li>
    );
}

export default function ShelfIndex({ tab, totals, bourbons }: ShelfProps) {
    return (
        <AppLayout title="Your stash">
            <div className="mx-auto max-w-[720px]">
                <div className="flex flex-wrap items-center justify-between gap-2">
                    <h1 className="font-display text-2xl font-medium tracking-wide">Your stash</h1>
                    {bourbons.data.length > 0 && (
                        <Button asChild size="touch">
                            <Link href="/catalog">{tab === 'wishlist' ? 'Add to wishlist' : 'Add bottle'}</Link>
                        </Button>
                    )}
                </div>
                <Tabs tab={tab} totals={totals} />
                {bourbons.data.length === 0 ? (
                    <Empty tab={tab} />
                ) : (
                    <ul data-testid="shelf" className="mt-4 rounded-lg border-2 bg-panel">
                        {bourbons.data.map((bourbon) => (
                            <Row key={bourbon.id} bourbon={bourbon} />
                        ))}
                    </ul>
                )}
                <PageLinks
                    label="Pages of your shelf"
                    page={bourbons.current_page}
                    last={bourbons.last_page}
                    address={(page) => address(tab, page)}
                />
            </div>
        </AppLayout>
    );
}
