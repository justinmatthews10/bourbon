import type { RefObject } from 'react';

import { PageLinks } from '@/components/page-links';
import { describeStars } from '@/components/stars';
import { TastingForm } from '@/components/tasting-form';
import { TastingItem } from '@/components/tasting-item';
import { Button } from '@/components/ui/button';
import type { Release } from '@/types';
import type { TastingHistory } from '@/types/tasting';

interface MyTastingsProps {
    product: { id: number; name: string; releases: Release[] };
    tastings: TastingHistory;
    /** Shows the form for a new rating instead of the list. */
    rating: boolean;
    onRate: () => void;
    onStop: () => void;
    heading: RefObject<HTMLHeadingElement | null>;
    address: (page: number) => string;
}

function History({ tastings, onRate, address }: Pick<MyTastingsProps, 'tastings' | 'onRate' | 'address'>) {
    const { total, average, items, page, last_page: last } = tastings;

    return (
        <>
            {total === 0 ? (
                <p className="mt-2">
                    No tastings yet.
                    <span className="block text-muted-foreground">Rate a pour to start your notes.</span>
                </p>
            ) : (
                <p data-testid="average" className="mt-2">
                    Your average: {describeStars(average!)}, from {total === 1 ? '1 tasting' : `${total} tastings`}
                </p>
            )}
            <Button type="button" variant="outline" size="touch" className="my-4" onClick={onRate}>
                Rate a pour
            </Button>
            {total > 0 && (
                <ul>
                    {items.map((tasting, index) => (
                        <TastingItem key={tasting.id} tasting={tasting} latest={page === 1 && index === 0} />
                    ))}
                </ul>
            )}
            <PageLinks
                label="Pages of tastings"
                page={page}
                last={last}
                address={address}
                previous="Newer"
                next="Older"
                preserveScroll
            />
        </>
    );
}

/** The person's own ratings of one bourbon, on its page. */
export function MyTastings({ product, tastings, rating, onRate, onStop, heading, address }: MyTastingsProps) {
    return (
        <section
            aria-labelledby="tastings-heading"
            data-testid="my-tastings"
            className="min-w-0 rounded-lg border-2 bg-panel p-4"
        >
            <h2 ref={heading} id="tastings-heading" tabIndex={-1} className="text-lg font-medium outline-none">
                {rating ? 'Rate a pour' : 'Your tastings'}
            </h2>
            {rating ? (
                <div className="mt-4">
                    <TastingForm
                        action={`/catalog/${product.id}/tastings`}
                        method="post"
                        shown={{ shown_newest: tastings.shown_newest }}
                        releases={product.releases}
                        flavorTags={tastings.flavor_tags}
                        submitLabel="Save rating"
                        onSaved={onStop}
                        cancel={
                            <Button
                                type="button"
                                variant="outline"
                                size="touch"
                                onClick={() => {
                                    onStop();
                                    heading.current?.focus();
                                }}
                            >
                                Cancel
                            </Button>
                        }
                    />
                </div>
            ) : (
                <History tastings={tastings} onRate={onRate} address={address} />
            )}
        </section>
    );
}
