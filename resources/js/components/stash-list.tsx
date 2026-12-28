import { Link } from '@inertiajs/react';

import { StashActions } from '@/components/stash-actions';
import { StashPicture } from '@/components/stash-picture';
import { describeStars } from '@/components/stars';
import { describeBottles, stateNames } from '@/lib/shelf';
import { countStoppers, type Stoppers } from '@/lib/stoppers';
import { MINE, type StashBourbon, type Whose } from '@/lib/stash';

/** In a friend's stash, what the person looking has of the same whiskey. Nothing when it isn't on their shelf. */
export function YourSide({ bourbon: { mine } }: { bourbon: StashBourbon }) {
    if (!mine) return null;

    return (
        <p data-testid="your-side" className="text-sm">
            You: {mine.state === 'wishlist' ? 'on your wishlist' : stateNames[mine.state].toLowerCase()}
            {mine.rating && ` · Your rating: ${describeStars(mine.rating)}`}
        </p>
    );
}

interface RowProps {
    whose: Whose;
    bourbon: StashBourbon;
    stoppers: Stoppers;
    alwaysFinished: boolean;
    onPreview: (id: number) => void;
}

function Row({ bourbon, stoppers, whose, alwaysFinished, onPreview }: RowProps) {
    const { id, name, brand, my_rating: rating } = bourbon;
    const stopperCount = bourbon.has_stopper_letter && countStoppers(stoppers);
    const bottles = describeBottles(bourbon, alwaysFinished);

    return (
        <li
            data-testid="shelf-row"
            onPointerEnter={() => onPreview(id)}
            onFocus={() => onPreview(id)}
            className="flex flex-wrap items-center justify-between gap-x-4 gap-y-2 border-b p-4 last:border-b-0"
        >
            <div className="flex min-w-0 grow basis-52 items-center gap-3">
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
                    {stopperCount && (
                        <p data-testid="stopper-count" className="text-sm">
                            Stoppers: {stopperCount}
                        </p>
                    )}
                    {rating && (
                        <p data-testid="my-rating" className="text-sm">
                            {whose.theirs ? 'Their' : 'Your'} rating: {describeStars(rating)}
                        </p>
                    )}
                    <YourSide bourbon={bourbon} />
                </div>
            </div>
            {!whose.theirs && <StashActions bourbon={bourbon} />}
        </li>
    );
}

interface StashListProps {
    bourbons: StashBourbon[];
    stoppers: Stoppers;
    whose?: Whose;
    /** The person is looking for finished bottles, so count those too. */
    alwaysFinished?: boolean;
    onPreview: (id: number) => void;
}

/** One tab as a list, with one-tap changes in the person's own. */
export function StashList({ bourbons, stoppers, whose = MINE, alwaysFinished = false, onPreview }: StashListProps) {
    return (
        <ul data-testid="shelf" className="mt-4 rounded-lg border-2 bg-panel">
            {bourbons.map((bourbon) => (
                <Row
                    key={bourbon.id}
                    bourbon={bourbon}
                    stoppers={stoppers}
                    whose={whose}
                    alwaysFinished={alwaysFinished}
                    onPreview={onPreview}
                />
            ))}
        </ul>
    );
}
