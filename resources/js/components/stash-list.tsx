import { Link } from '@inertiajs/react';

import { StashActions } from '@/components/stash-actions';
import { StashPicture } from '@/components/stash-picture';
import { describeStars } from '@/components/stars';
import { describeBottles } from '@/lib/shelf';
import type { StashBourbon } from '@/lib/stash';

interface RowProps {
    bourbon: StashBourbon;
    alwaysFinished: boolean;
    onPreview: (id: number) => void;
}

function Row({ bourbon, alwaysFinished, onPreview }: RowProps) {
    const { id, name, brand, my_rating: rating } = bourbon;
    const bottles = describeBottles(bourbon, alwaysFinished);

    return (
        <li
            data-testid="shelf-row"
            onPointerEnter={() => onPreview(id)}
            onFocus={() => onPreview(id)}
            className="flex flex-wrap items-center justify-between gap-x-4 gap-y-2 border-b p-4 last:border-b-0"
        >
            <div className="flex min-w-0 grow basis-60 items-center gap-3">
                <StashPicture bourbon={bourbon} className="h-16 w-12 shrink-0" />
                <div className="min-w-0">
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
            </div>
            <StashActions bourbon={bourbon} />
        </li>
    );
}

interface StashListProps {
    bourbons: StashBourbon[];
    /** The person is looking for finished bottles, so count those too. */
    alwaysFinished: boolean;
    onPreview: (id: number) => void;
}

/** One tab as a list, with one-tap changes. */
export function StashList({ bourbons, alwaysFinished, onPreview }: StashListProps) {
    return (
        <ul data-testid="shelf" className="mt-4 rounded-lg border-2 bg-panel">
            {bourbons.map((bourbon) => (
                <Row key={bourbon.id} bourbon={bourbon} alwaysFinished={alwaysFinished} onPreview={onPreview} />
            ))}
        </ul>
    );
}
