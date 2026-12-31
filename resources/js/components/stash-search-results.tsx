import { Link } from '@inertiajs/react';

import { ClearFilters } from '@/components/clear-filters';
import { BothSides } from '@/components/stash-friend-list';
import { describeStars } from '@/components/stars';
import { Button } from '@/components/ui/button';
import { describeShelf } from '@/lib/shelf';
import { missingLetters, type Stoppers } from '@/lib/stoppers';
import { countFilters, meansFinished, MINE, type Asked, type StashBourbon, type Whose } from '@/lib/stash';
import { cn } from '@/lib/utils';

interface ResultProps {
    bourbon: StashBourbon;
    stoppers: Stoppers;
    whose: Whose;
    alwaysFinished: boolean;
}

function Result({ bourbon, stoppers, whose, alwaysFinished }: ResultProps) {
    const { id, name, brand, state, my_rating: rating } = bourbon;
    // For the store. A friend's are no shopping list.
    const missing = !whose.theirs && bourbon.has_stopper_letter && !!stoppers?.length && missingLetters(stoppers);

    const row = { 'data-testid': 'shelf-result', className: 'grid gap-0.5 px-4 py-3' };
    const words = (
        <>
            <span className="font-medium wrap-anywhere">{name}</span>
            {brand !== name && <span className="text-sm wrap-anywhere text-muted-foreground">{brand}</span>}
            <span data-testid="on-shelf">{describeShelf(state, bourbon, alwaysFinished, whose.theirs)}</span>
            {missing && (
                <span data-testid="stoppers-missing" className="text-sm">
                    Stoppers: need {missing}
                </span>
            )}
            {whose.theirs ? (
                <BothSides bourbon={bourbon} whose={whose} />
            ) : (
                <span data-testid="my-rating" className="text-sm">
                    {rating ? `Your rating: ${describeStars(rating)}` : 'Not rated yet'}
                </span>
            )}
        </>
    );

    return (
        <li className="border-b last:border-b-0">
            {whose.preview ? (
                <div {...row}>{words}</div>
            ) : (
                <Link
                    href={`/catalog/${id}`}
                    {...row}
                    className={cn(
                        row.className,
                        'hover:bg-slot focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-ring',
                    )}
                >
                    {words}
                </Link>
            )}
        </li>
    );
}

interface StashSearchResultsProps {
    asked: Asked;
    /** With what's in the search box by now. */
    wanted: Asked;
    bourbons: StashBourbon[];
    stoppers: Stoppers;
    whose?: Whose;
}

/** The store lookup: every match on the whole shelf, in a plain list. */
export function StashSearchResults({ asked, wanted, bourbons, stoppers, whose = MINE }: StashSearchResultsProps) {
    const { q, filters } = asked;
    const filtered = countFilters(filters) > 0;
    if (bourbons.length === 0) {
        return (
            <div data-testid="no-results" className="mt-3 rounded-lg border-2 bg-panel p-6">
                <p>{filtered ? 'Your filters are on, so they may be hiding it.' : 'It may still be in the catalog.'}</p>
                <div className="mt-4 flex flex-wrap gap-2">
                    {filtered && (
                        <Button asChild size="touch">
                            <ClearFilters asked={wanted} label="Search without filters" />
                        </Button>
                    )}
                    {!whose.preview && (
                        <Button asChild size="touch" variant={filtered ? 'outline' : 'default'}>
                            <Link href={`/catalog?${new URLSearchParams({ q })}`}>Search the catalog</Link>
                        </Button>
                    )}
                </div>
            </div>
        );
    }

    return (
        <ul data-testid="shelf-results" className="mt-3 rounded-lg border-2 bg-panel">
            {bourbons.map((bourbon) => (
                <Result
                    key={bourbon.id}
                    bourbon={bourbon}
                    stoppers={stoppers}
                    whose={whose}
                    alwaysFinished={meansFinished(q) || filters.status === 'finished'}
                />
            ))}
        </ul>
    );
}
