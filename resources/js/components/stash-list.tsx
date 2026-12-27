import { Link } from '@inertiajs/react';

import { MoveButton } from '@/components/bottle-moves';
import { ChooseState } from '@/components/choose-state';
import { describeStars } from '@/components/stars';
import { Button } from '@/components/ui/button';
import { addAddress, describeBottles } from '@/lib/shelf';
import type { StashBourbon } from '@/lib/stash';

function Row({ bourbon, alwaysFinished }: { bourbon: StashBourbon; alwaysFinished: boolean }) {
    const { id, name, brand, state, my_rating: rating, next_to_open: toOpen, next_to_finish: toFinish } = bourbon;
    const bottles = describeBottles(bourbon, alwaysFinished);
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
                {state === 'wishlist' && <ChooseState product={bourbon} shown={state} state="tasted" stay />}
            </div>
        </li>
    );
}

interface StashListProps {
    bourbons: StashBourbon[];
    /** The person is looking for finished bottles, so count those too. */
    alwaysFinished: boolean;
}

/** One tab as a list, with one-tap changes. */
export function StashList({ bourbons, alwaysFinished }: StashListProps) {
    return (
        <ul data-testid="shelf" className="mt-4 rounded-lg border-2 bg-panel">
            {bourbons.map((bourbon) => (
                <Row key={bourbon.id} bourbon={bourbon} alwaysFinished={alwaysFinished} />
            ))}
        </ul>
    );
}
