import { Link } from '@inertiajs/react';

import { ClearFilters } from '@/components/clear-filters';
import { describeStars } from '@/components/stars';
import { Button } from '@/components/ui/button';
import { describeShelf } from '@/lib/shelf';
import { countFilters, meansFinished, type Asked, type StashBourbon } from '@/lib/stash';

function Result({ bourbon, alwaysFinished }: { bourbon: StashBourbon; alwaysFinished: boolean }) {
    const { id, name, brand, state, my_rating: rating } = bourbon;

    return (
        <li className="border-b last:border-b-0">
            <Link
                href={`/catalog/${id}`}
                data-testid="shelf-result"
                className="grid gap-0.5 px-4 py-3 hover:bg-slot focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-ring"
            >
                <span className="font-medium wrap-anywhere">{name}</span>
                {brand !== name && <span className="text-sm wrap-anywhere text-muted-foreground">{brand}</span>}
                <span data-testid="on-shelf">{describeShelf(state, bourbon, alwaysFinished)}</span>
                <span data-testid="my-rating" className="text-sm">
                    {rating ? `Your rating: ${describeStars(rating)}` : 'Not rated yet'}
                </span>
            </Link>
        </li>
    );
}

interface StashSearchResultsProps {
    asked: Asked;
    /** With what's in the search box by now. */
    wanted: Asked;
    bourbons: StashBourbon[];
}

/** The store lookup: every match on the whole shelf, in a plain list. */
export function StashSearchResults({ asked, wanted, bourbons }: StashSearchResultsProps) {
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
                    <Button asChild size="touch" variant={filtered ? 'outline' : 'default'}>
                        <Link href={`/catalog?${new URLSearchParams({ q })}`}>Search the catalog</Link>
                    </Button>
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
                    alwaysFinished={meansFinished(q) || filters.status === 'finished'}
                />
            ))}
        </ul>
    );
}
