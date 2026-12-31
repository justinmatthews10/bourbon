import { Link } from '@inertiajs/react';

import { StashBrowser, type Stash } from '@/components/stash-browser';
import { Button } from '@/components/ui/button';
import { AppLayout } from '@/layouts/app-layout';
import { findAddress, shelfStates } from '@/lib/shelf';
import type { Asked } from '@/lib/stash';
import type { ShelfState } from '@/types/shelf';

const emptyWords: Record<ShelfState, { title: string; text: string; button: string }> = {
    owned: { title: 'Your stash is empty.', text: 'Add the first bottle you own.', button: 'Add bottle' },
    tasted: { title: 'No tastings yet.', text: 'Rate a pour to start your notes.', button: 'Rate a pour' },
    wishlist: {
        title: 'Your wishlist is empty.',
        text: "Add a whiskey you're looking for and it'll wait here.",
        button: 'Add to wishlist',
    },
};

function Empty({ tab }: { tab: ShelfState }) {
    const { title, text, button } = emptyWords[tab];

    return (
        <section data-testid="shelf-empty" className="mt-4 rounded-lg border-2 border-trim bg-panel p-8 text-center">
            <h2 className="text-lg font-medium">{title}</h2>
            <p className="mt-2">{text}</p>
            <Button asChild size="touch" className="mt-4">
                <Link href={tab === 'tasted' ? '/catalog?rate=true' : findAddress(tab)}>{button}</Link>
            </Button>
        </section>
    );
}

export default function ShelfIndex({ tab, q, filters, ...stash }: Omit<Asked, 'path'> & Stash) {
    const isEmpty = shelfStates.every((state) => stash.totals[state] === 0);
    const adding = tab === 'wishlist' && !q ? 'wishlist' : 'owned';

    return (
        <AppLayout title="Your stash">
            <StashBrowser
                asked={{ path: '/shelf', tab, q, filters }}
                stash={stash}
                heading={
                    <div className="flex min-h-11 flex-wrap items-center justify-between gap-2">
                        <h1 className="font-display text-2xl font-medium tracking-wide">Your stash</h1>
                        {!isEmpty && (
                            <Button asChild size="touch">
                                <Link href={findAddress(adding)}>
                                    {adding === 'wishlist' ? 'Add to wishlist' : 'Add bottle'}
                                </Link>
                            </Button>
                        )}
                    </div>
                }
                empty={<Empty tab={tab} />}
            />
        </AppLayout>
    );
}
