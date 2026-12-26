import { Link, router } from '@inertiajs/react';
import { useEffect, useRef, useState } from 'react';

import { BottleImage } from '@/components/bottle-image';
import { Rarity } from '@/components/rarity';
import { ReviewBadge } from '@/components/review-badge';
import { describeStars } from '@/components/stars';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { AppLayout } from '@/layouts/app-layout';
import { describeAge } from '@/lib/bourbon';
import type { Product } from '@/types';

interface Results {
    data: Product[];
    total: number;
    current_page: number;
    last_page: number;
}

const TYPING_PAUSE_MS = 250;

const address = (q: string, page = 1) => {
    const query = new URLSearchParams({ ...(q && { q }), ...(page > 1 && { page: String(page) }) }).toString();

    return query ? `/catalog?${query}` : '/catalog';
};

/** What was searched for becomes the name on the form. */
const addAddress = (q: string) => `/suggestions/create${q && `?${new URLSearchParams({ name: q })}`}`;

function SearchBox({ q }: { q: string }) {
    const [typed, setTyped] = useState(q);
    const pause = useRef<number>(undefined);

    useEffect(() => {
        const stop = () => window.clearTimeout(pause.current);
        // Tapping a result right after typing opens it: a search still waiting must not take over.
        const stopListening = router.on('start', stop);

        return () => {
            stop();
            stopListening();
        };
    }, []);

    // Replaces the address, so Back leaves the search instead of undoing it letter by letter.
    const search = (text: string) =>
        router.get(address(text.trim()), {}, { replace: true, preserveState: true, preserveScroll: true });

    return (
        <form
            role="search"
            onSubmit={(event) => {
                event.preventDefault();
                search(typed);
            }}
            className="grid gap-1.5"
        >
            <Label htmlFor="q">Search by name, brand or distillery</Label>
            <Input
                id="q"
                name="q"
                type="search"
                value={typed}
                maxLength={100}
                autoComplete="off"
                autoCorrect="off"
                spellCheck={false}
                enterKeyHint="search"
                onChange={(event) => {
                    const text = event.target.value;
                    setTyped(text);
                    window.clearTimeout(pause.current);
                    pause.current = window.setTimeout(() => search(text), TYPING_PAUSE_MS);
                }}
            />
        </form>
    );
}

function Result({ product, myRating }: { product: Product; myRating?: string }) {
    return (
        <li className="border-b last:border-b-0">
            <Link
                href={`/catalog/${product.id}`}
                data-testid="result"
                className="flex items-center gap-3 p-3 hover:bg-slot focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-ring"
            >
                <BottleImage product={product} small className="h-20 w-12 shrink-0" />
                <span className="grid min-w-0 gap-0.5">
                    <span className="font-medium wrap-anywhere">{product.name}</span>
                    <span className="text-sm wrap-anywhere text-muted-foreground">{product.brand}</span>
                    <span className="text-sm">
                        {product.proof} proof · {describeAge(product.age_years)}
                    </span>
                    {product.availability && <Rarity availability={product.availability} className="text-sm" />}
                    {myRating && (
                        <span data-testid="my-rating" className="text-sm">
                            Your rating: {describeStars(myRating)}
                        </span>
                    )}
                    {product.review && (
                        <span>
                            <ReviewBadge review={product.review} />
                        </span>
                    )}
                </span>
            </Link>
        </li>
    );
}

function Pages({ q, results }: { q: string; results: Results }) {
    const { current_page: page, last_page: last } = results;
    if (last === 1) return null;

    return (
        <nav aria-label="Pages of results" className="mt-4 flex flex-wrap items-center justify-between gap-2">
            {page > 1 && (
                <Button asChild variant="outline" size="touch">
                    <Link href={address(q, page - 1)}>Previous</Link>
                </Button>
            )}
            <span className="text-sm">
                Page {page} of {last}
            </span>
            {page < last && (
                <Button asChild variant="outline" size="touch">
                    <Link href={address(q, page + 1)}>Next</Link>
                </Button>
            )}
        </nav>
    );
}

function describeCount(q: string, total: number) {
    if (total === 0) return q ? `Nothing in the catalog matches "${q}".` : 'The catalog is empty for now.';
    const bourbons = total === 1 ? '1 bourbon' : `${total} bourbons`;
    if (!q) return `${bourbons}, by name`;

    return `${bourbons} ${total === 1 ? 'matches' : 'match'} "${q}"`;
}

interface IndexProps {
    q: string;
    products: Results;
    /** The person's latest rating, by bourbon id. */
    my_ratings: Record<number, string>;
}

export default function CatalogIndex({ q, products, my_ratings: myRatings }: IndexProps) {
    return (
        <AppLayout title="Catalog">
            <div className="mx-auto max-w-[720px]">
                <h1 className="mb-4 text-2xl font-medium">Catalog</h1>
                <SearchBox q={q} />
                <p
                    role="status"
                    data-testid="result-count"
                    className="mt-3 text-sm wrap-anywhere text-muted-foreground"
                >
                    {describeCount(q, products.total)}
                </p>
                {products.total > 0 && (
                    <ul data-testid="results" className="mt-3 rounded-lg border-2 bg-panel">
                        {products.data.map((product) => (
                            <Result key={product.id} product={product} myRating={myRatings[product.id]} />
                        ))}
                    </ul>
                )}
                {products.total === 0 && q && (
                    <div data-testid="no-results" className="mt-3 rounded-lg border-2 bg-panel p-6">
                        <p>Check the spelling, or try fewer words.</p>
                        <div className="mt-4 flex flex-wrap gap-3">
                            <Button asChild size="touch">
                                <Link href={addAddress(q)}>Add this bourbon</Link>
                            </Button>
                            <Button asChild variant="outline" size="touch">
                                <Link href="/catalog">Show all bourbons</Link>
                            </Button>
                        </div>
                    </div>
                )}
                <Pages q={q} results={products} />
                {(products.total > 0 || !q) && (
                    <p className="mt-4 text-sm text-muted-foreground">
                        Can't find it?{' '}
                        <Link href={addAddress(q)} className="inline-flex min-h-11 items-center underline">
                            Add a missing bourbon
                        </Link>
                    </p>
                )}
            </div>
        </AppLayout>
    );
}
