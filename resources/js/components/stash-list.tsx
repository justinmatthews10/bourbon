import { Link } from '@inertiajs/react';

import { StashActions } from '@/components/stash-actions';
import { StashPicture } from '@/components/stash-picture';
import { describeStars } from '@/components/stars';
import { describeBottles, describeFinished } from '@/lib/shelf';
import { countStoppers, type Stoppers } from '@/lib/stoppers';
import type { StashBourbon } from '@/lib/stash';

interface RowProps {
    bourbon: StashBourbon;
    stoppers: Stoppers;
    alwaysFinished: boolean;
    onFinished: boolean;
    onPreview: (id: number) => void;
}

function Row({ bourbon, stoppers, alwaysFinished, onFinished, onPreview }: RowProps) {
    const { id, name, brand, my_rating: rating } = bourbon;
    const stopperCount = bourbon.has_stopper_letter && countStoppers(stoppers);
    const bottles = onFinished ? describeFinished(bourbon) : describeBottles(bourbon, alwaysFinished);

    return (
        <li
            data-testid="shelf-row"
            onPointerEnter={() => onPreview(id)}
            onFocus={() => onPreview(id)}
            className="flex flex-wrap items-center justify-between gap-x-4 gap-y-2 border-b p-4 last:border-b-0"
        >
            <div className="flex min-w-0 grow basis-52 items-center gap-3">
                <StashPicture bourbon={bourbon} empty={onFinished} className="h-16 w-12 shrink-0" />
                <div className="min-w-0">
                    <Link
                        href={`/catalog/${id}`}
                        className="inline-flex min-h-11 max-w-full items-center font-medium underline"
                    >
                        <span className="min-w-0 wrap-anywhere">{name}</span>
                    </Link>
                    {brand !== name && <p className="text-sm wrap-anywhere text-muted-foreground">{brand}</p>}
                    {bottles && <p data-testid="bottle-counts">{bottles}</p>}
                    {stopperCount && (
                        <p data-testid="stopper-count" className="text-sm">
                            Stoppers: {stopperCount}
                        </p>
                    )}
                    {rating && (
                        <p data-testid="my-rating" className="text-sm">
                            Your rating: {describeStars(rating)}
                        </p>
                    )}
                </div>
            </div>
            <StashActions bourbon={bourbon} onFinished={onFinished} />
        </li>
    );
}

interface StashListProps {
    bourbons: StashBourbon[];
    stoppers: Stoppers;
    /** The person is looking for finished bottles, so count those too. */
    alwaysFinished?: boolean;
    /** On the Finished tab: drawn as empty glass, with the month. */
    onFinished?: boolean;
    onPreview: (id: number) => void;
}

/** One tab of the person's own as a list, with one-tap changes. */
export function StashList({
    bourbons,
    stoppers,
    alwaysFinished = false,
    onFinished = false,
    onPreview,
}: StashListProps) {
    return (
        <ul data-testid="shelf" className="mt-4 rounded-lg border-2 bg-panel">
            {bourbons.map((bourbon) => (
                <Row
                    key={bourbon.id}
                    bourbon={bourbon}
                    stoppers={stoppers}
                    alwaysFinished={alwaysFinished}
                    onFinished={onFinished}
                    onPreview={onPreview}
                />
            ))}
        </ul>
    );
}
