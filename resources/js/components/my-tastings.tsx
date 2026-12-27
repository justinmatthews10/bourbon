import { Link } from '@inertiajs/react';
import { useRef, useState } from 'react';

import { ConfirmRemove } from '@/components/confirm-remove';
import { describeStars, Stars } from '@/components/stars';
import { TastingForm } from '@/components/tasting-form';
import { Button } from '@/components/ui/button';
import { describeDay } from '@/lib/dates';
import type { ReleaseChoice, Tasting, TastingHistory } from '@/types/tasting';

interface MyTastingsProps {
    product: { id: number; name: string; releases: ReleaseChoice[] };
    tastings: TastingHistory;
}

function Note({ label, text }: { label: string; text: string | null }) {
    if (!text) return null;

    return (
        <div>
            <dt className="text-sm text-muted-foreground">{label}</dt>
            <dd className="wrap-anywhere whitespace-pre-line">{text}</dd>
        </div>
    );
}

function Item({ tasting, latest }: { tasting: Tasting; latest: boolean }) {
    const day = describeDay(tasting.tasted_on);

    return (
        <li data-testid="tasting" className="grid gap-2 border-t py-4">
            <div>
                <p className="flex flex-wrap items-center gap-x-2 gap-y-1">
                    <Stars stars={Number(tasting.stars)} className="size-5" />
                    <span className="font-medium">{describeStars(tasting.stars)}</span>
                    {latest && (
                        <span data-testid="latest" className="rounded-md border px-2 py-0.5 text-sm">
                            Latest
                        </span>
                    )}
                </p>
                <p className="mt-1 text-sm wrap-anywhere text-muted-foreground">
                    {day}
                    {tasting.release && ` · ${tasting.release.label}`}
                </p>
            </div>
            {(tasting.nose || tasting.palate || tasting.finish) && (
                <dl className="grid gap-2">
                    <Note label="Nose" text={tasting.nose} />
                    <Note label="Palate" text={tasting.palate} />
                    <Note label="Finish" text={tasting.finish} />
                </dl>
            )}
            {tasting.flavor_tags.length > 0 && (
                <ul aria-label="Flavors" className="flex flex-wrap gap-1.5">
                    {tasting.flavor_tags.map((tag) => (
                        <li key={tag.id} className="rounded-md bg-slot px-2 py-0.5 text-sm">
                            {tag.name}
                        </li>
                    ))}
                </ul>
            )}
            <div className="flex flex-wrap gap-2">
                <Button asChild variant="outline" size="touch">
                    <Link href={`/tastings/${tasting.id}/edit`} aria-label={`Edit the tasting from ${day}`}>
                        Edit
                    </Link>
                </Button>
                <ConfirmRemove
                    action={`/tastings/${tasting.id}`}
                    shown={{ shown_version: tasting.version }}
                    name={`Remove the tasting from ${day}`}
                    title="Remove this tasting?"
                    data-testid="remove-tasting"
                >
                    <p>
                        Your rating of {describeStars(tasting.stars)} from {day} goes away, with its notes and flavors.
                        This can't be undone.
                    </p>
                </ConfirmRemove>
            </div>
        </li>
    );
}

function Pages({ productId, tastings }: { productId: number; tastings: TastingHistory }) {
    const { page, last_page: last } = tastings;
    if (last === 1) return null;
    const address = (number: number) => `/catalog/${productId}?tastings=${number}`;

    return (
        <nav aria-label="Pages of tastings" className="flex flex-wrap items-center justify-between gap-2 border-t pt-4">
            {page > 1 && (
                <Button asChild variant="outline" size="touch">
                    <Link href={address(page - 1)} preserveScroll>
                        Newer
                    </Link>
                </Button>
            )}
            <span className="text-sm">
                Page {page} of {last}
            </span>
            {page < last && (
                <Button asChild variant="outline" size="touch">
                    <Link href={address(page + 1)} preserveScroll>
                        Older
                    </Link>
                </Button>
            )}
        </nav>
    );
}

/** The person's own ratings of one bourbon, on its page. */
export function MyTastings({ product, tastings }: MyTastingsProps) {
    const [rating, setRating] = useState(false);
    const heading = useRef<HTMLHeadingElement>(null);
    const { total } = tastings;

    const close = () => {
        setRating(false);
        heading.current?.focus();
    };

    return (
        <section
            aria-labelledby="tastings-heading"
            data-testid="my-tastings"
            className="mt-4 min-w-0 rounded-lg border-2 bg-panel p-4"
        >
            <h2 ref={heading} id="tastings-heading" tabIndex={-1} className="text-lg font-medium outline-none">
                {rating ? 'Rate a pour' : 'Your tastings'}
            </h2>
            {rating ? (
                <div className="mt-4">
                    <TastingForm
                        action={`/catalog/${product.id}/tastings`}
                        method="post"
                        shown={{ newest_shown: tastings.newest_id }}
                        releases={product.releases}
                        flavorTags={tastings.flavor_tags}
                        submitLabel="Save rating"
                        onSaved={() => setRating(false)}
                        cancel={
                            <Button type="button" variant="outline" size="touch" onClick={close}>
                                Cancel
                            </Button>
                        }
                    />
                </div>
            ) : (
                <>
                    {total === 0 ? (
                        <p className="mt-2">
                            No tastings yet.
                            <span className="block text-muted-foreground">Rate a pour to start your notes.</span>
                        </p>
                    ) : (
                        <p data-testid="average" className="mt-2">
                            Your average: {describeStars(tastings.average!)}, from{' '}
                            {total === 1 ? '1 tasting' : `${total} tastings`}
                        </p>
                    )}
                    <Button
                        type="button"
                        variant="outline"
                        size="touch"
                        className="my-4"
                        data-testid="rate"
                        onClick={() => {
                            setRating(true);
                            heading.current?.focus();
                        }}
                    >
                        Rate a pour
                    </Button>
                    {total > 0 && (
                        <ul>
                            {tastings.items.map((tasting, index) => (
                                <Item key={tasting.id} tasting={tasting} latest={tastings.page === 1 && index === 0} />
                            ))}
                        </ul>
                    )}
                    <Pages productId={product.id} tastings={tastings} />
                </>
            )}
        </section>
    );
}
