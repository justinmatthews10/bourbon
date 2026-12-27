import { Link } from '@inertiajs/react';

import { ConfirmRemove } from '@/components/confirm-remove';
import { describeStars, Stars } from '@/components/stars';
import { Button } from '@/components/ui/button';
import { describeDay } from '@/lib/dates';
import type { Tasting } from '@/types/tasting';

function Note({ label, text }: { label: string; text: string | null }) {
    if (!text) return null;

    return (
        <div>
            <dt className="text-sm text-muted-foreground">{label}</dt>
            <dd className="wrap-anywhere whitespace-pre-line">{text}</dd>
        </div>
    );
}

/** One rating in the history. */
export function TastingItem({ tasting, latest }: { tasting: Tasting; latest: boolean }) {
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
