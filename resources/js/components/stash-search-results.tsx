import { Link } from '@inertiajs/react';

import { describeStars } from '@/components/stars';
import { Button } from '@/components/ui/button';
import { describeShelf } from '@/lib/shelf';
import { meansFinished, type Asked, type StashBourbon } from '@/lib/stash';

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

/** The store lookup: every match on the whole shelf, in a plain list. */
export function StashSearchResults({ asked, bourbons }: { asked: Asked; bourbons: StashBourbon[] }) {
    const { q, filters } = asked;
    if (bourbons.length === 0) {
        return (
            <div data-testid="no-results" className="mt-3 rounded-lg border-2 bg-panel p-6">
                <p>It may still be in the catalog.</p>
                <Button asChild size="touch" className="mt-4">
                    <Link href={`/catalog?${new URLSearchParams({ q })}`}>Search the catalog</Link>
                </Button>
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
