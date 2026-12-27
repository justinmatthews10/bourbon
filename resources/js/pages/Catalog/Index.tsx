import { Link, router } from '@inertiajs/react';
import { useEffect, useRef, useState } from 'react';

import { BottleImage } from '@/components/bottle-image';
import { PageLinks } from '@/components/page-links';
import { Rarity } from '@/components/rarity';
import { ReviewBadge } from '@/components/review-badge';
import { describeStars } from '@/components/stars';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { AppLayout } from '@/layouts/app-layout';
import { describeAge } from '@/lib/bourbon';
import { addAddress as shelfAddress, describeShelf, rateAddress } from '@/lib/shelf';
import type { Product } from '@/types';
import type { ShelfLine } from '@/types/shelf';

interface Results {
    data: Product[];
    total: number;
    current_page: number;
    last_page: number;
}

const TYPING_PAUSE_MS = 250;

const address = ({ q, rate }: Pick<CatalogProps, 'q' | 'rate'>, page = 1) => {
    const query = new URLSearchParams({
        ...(q && { q }),
        ...(rate && { rate: 'true' }),
        ...(page > 1 && { page: String(page) }),
    }).toString();

    return query ? `/catalog?${query}` : '/catalog';
};

/** What was searched for becomes the name on the form. */
const addAddress = (q: string) => `/suggestions/create${q && `?${new URLSearchParams({ name: q })}`}`;

function SearchBox({ q, rate }: Pick<CatalogProps, 'q' | 'rate'>) {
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
        router.get(address({ q: text.trim(), rate }), {}, { replace: true, preserveState: true, preserveScroll: true });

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

interface ResultProps {
    product: Product;
    mine?: ShelfLine;
    myRating?: string;
    rate: boolean;
}

function Result({ product, mine, myRating, rate }: ResultProps) {
    return (
        <li className="flex items-center border-b last:border-b-0">
            <Link
                href={rate ? rateAddress(product.id) : `/catalog/${product.id}`}
                data-testid="result"
                className="flex min-w-0 grow items-center gap-3 p-3 hover:bg-slot focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-ring"
            >
                <BottleImage product={product} small className="h-20 w-12 shrink-0" />
                <span className="grid min-w-0 gap-0.5">
                    <span className="font-medium wrap-anywhere">{product.name}</span>
                    <span className="text-sm wrap-anywhere text-muted-foreground">{product.brand}</span>
                    <span className="text-sm">
                        {product.proof} proof · {describeAge(product.age_years)}
                    </span>
                    {product.availability && <Rarity availability={product.availability} className="text-sm" />}
                    {mine && (
                        <span data-testid="on-shelf" className="text-sm font-medium">
                            {describeShelf(mine.state, mine)}
                        </span>
                    )}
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
            <Button asChild variant="outline" size="touch" className="mr-3">
                {rate ? (
                    <Link href={rateAddress(product.id)} aria-label={`Rate ${product.name}`}>
                        Rate
                    </Link>
                ) : (
                    <Link href={shelfAddress(product.id)} aria-label={`Add ${product.name}`}>
                        Add
                    </Link>
                )}
            </Button>
        </li>
    );
}

function describeCount(q: string, total: number) {
    if (total === 0) return q ? `Nothing in the catalog matches "${q}".` : 'The catalog is empty for now.';
    const bourbons = total === 1 ? '1 bourbon' : `${total} bourbons`;
    if (!q) return `${bourbons}, by name`;

    return `${bourbons} ${total === 1 ? 'matches' : 'match'} "${q}"`;
}

interface CatalogProps {
    q: string;
    /** The person came to rate one, not to add one. */
    rate: boolean;
    products: Results;
    /** By product id, only those on the person's shelf. */
    mine: Record<number, ShelfLine | undefined>;
    /** The person's latest rating, by bourbon id. */
    my_ratings: Record<number, string>;
}

export default function CatalogIndex({ q, rate, products, mine, my_ratings: myRatings }: CatalogProps) {
    return (
        <AppLayout title="Catalog">
            <div className="mx-auto max-w-[720px]">
                <h1 className="mb-4 text-2xl font-medium">Catalog</h1>
                {rate && <p className="mb-4">Find the bourbon you tasted, then rate it.</p>}
                <SearchBox q={q} rate={rate} />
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
                            <Result
                                key={product.id}
                                product={product}
                                mine={mine[product.id]}
                                myRating={myRatings[product.id]}
                                rate={rate}
                            />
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
                                <Link href={address({ q: '', rate })}>Show all bourbons</Link>
                            </Button>
                        </div>
                    </div>
                )}
                <PageLinks
                    label="Pages of results"
                    page={products.current_page}
                    last={products.last_page}
                    address={(page) => address({ q, rate }, page)}
                />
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
