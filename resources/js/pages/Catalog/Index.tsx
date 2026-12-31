import { Link } from '@inertiajs/react';
import { useState } from 'react';

import { BottleImage } from '@/components/bottle-image';
import { CatalogControls } from '@/components/catalog-controls';
import { ClearFiltersLink } from '@/components/filter-controls';
import { PageLinks } from '@/components/page-links';
import { Rarity } from '@/components/rarity';
import { ReviewBadge } from '@/components/review-badge';
import { SearchBox } from '@/components/search-box';
import { describeStars } from '@/components/stars';
import { Button } from '@/components/ui/button';
import { AppLayout } from '@/layouts/app-layout';
import { describeAge } from '@/lib/bourbon';
import {
    catalogAddress,
    countFilters,
    describeFilters,
    NO_FILTERS,
    searchedFor,
    useWanted,
    type Asked,
    type Sort,
} from '@/lib/catalog';
import { addAddress as shelfAddress, describeShelf, rateAddress } from '@/lib/shelf';
import type { Product } from '@/types';
import type { ShelfLine, ShelfState } from '@/types/shelf';

interface Results {
    data: Product[];
    total: number;
    current_page: number;
    last_page: number;
}

/** What was searched for becomes the name on the form. */
const addAddress = (q: string) => `/suggestions/create${q && `?${new URLSearchParams({ name: q })}`}`;

interface ResultProps {
    product: Product;
    mine?: ShelfLine;
    myRating?: string;
    rate: boolean;
    add: ShelfState | null;
}

function Result({ product, mine, myRating, rate, add }: ResultProps) {
    // The form would offer another bottle instead, or nothing new.
    const cantWish = add === 'wishlist' && (mine?.state === 'owned' || mine?.state === 'wishlist');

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
            {!cantWish && (
                <Button asChild variant="outline" size="touch" className="mr-3">
                    {rate ? (
                        <Link href={rateAddress(product.id)} aria-label={`Rate ${product.name}`}>
                            Rate
                        </Link>
                    ) : (
                        <Link href={shelfAddress(product.id, add ?? undefined)} aria-label={`Add ${product.name}`}>
                            Add
                        </Link>
                    )}
                </Button>
            )}
        </li>
    );
}

const inOrder: Record<Sort, string> = {
    name: 'by name',
    rarity: 'rarest first',
    proof: 'highest proof first',
    age: 'oldest first',
    price: 'lowest price first',
};

function describeCount({ q, filters, sort }: Asked, total: number) {
    const filtered = countFilters(filters) > 0;
    const what = `${q && ` "${q}"`}${filtered ? `: ${describeFilters(filters)}` : ''}`;
    if (total === 0) return what ? `Nothing in the catalog matches${what}.` : 'The catalog is empty for now.';
    const whiskeys = total === 1 ? '1 whiskey' : `${total} whiskeys`;
    if (!what) return `${whiskeys}, ${inOrder[sort ?? 'name']}`;

    return `${whiskeys} ${total === 1 ? 'matches' : 'match'}${what}`;
}

/** A filter is the likelier reason than a whiskey we don't have, so taking those off comes first. */
function NoResults({ asked, wanted }: { asked: Asked; wanted: Asked }) {
    const { q, filters } = asked;
    const filtered = countFilters(filters) > 0;

    return (
        <div data-testid="no-results" className="mt-3 rounded-lg border-2 bg-panel p-6">
            <p>{filtered ? 'Try fewer filters.' : 'Check the spelling, or try fewer words.'}</p>
            <div className="mt-4 flex flex-wrap gap-3">
                {filtered && (
                    <Button asChild size="touch">
                        <ClearFiltersLink
                            href={catalogAddress({ ...wanted, filters: NO_FILTERS })}
                            label={q ? 'Search without filters' : 'Show all whiskeys'}
                        />
                    </Button>
                )}
                {q && (
                    <Button asChild variant={filtered ? 'outline' : 'default'} size="touch">
                        <Link href={addAddress(q)}>Add this whiskey</Link>
                    </Button>
                )}
                {q && !filtered && (
                    <Button asChild variant="outline" size="touch">
                        <Link href={catalogAddress({ ...wanted, q: '' })}>Show all whiskeys</Link>
                    </Button>
                )}
            </div>
        </div>
    );
}

const titles: Record<ShelfState, string> = {
    owned: 'Add a bottle',
    tasted: 'Add a tasted whiskey',
    wishlist: 'Add to your wishlist',
};

interface CatalogProps extends Asked {
    products: Results;
    /** By product id, only those in the person's stash. */
    mine: Record<number, ShelfLine | undefined>;
    /** The person's latest rating, by bourbon id. */
    my_ratings: Record<number, string>;
}

export default function CatalogIndex({ products, mine, my_ratings: myRatings, ...page }: CatalogProps) {
    const { q, rate, add, filters, sort } = page;
    const asked: Asked = { q, rate, add, filters, sort };
    const [typed, setTyped] = useState(q);
    const { wanted, loaded, addsStep } = useWanted(asked, typed);
    const isShown = catalogAddress(wanted) === catalogAddress(asked);
    const narrowed = !!q || countFilters(filters) > 0;
    const title = add ? titles[add] : 'Catalog';

    return (
        <AppLayout title={title}>
            <div className="mx-auto max-w-[720px]">
                <h1 className="mb-4 text-2xl font-medium">{title}</h1>
                {rate && <p className="mb-4">Find the whiskey you tasted, then rate it.</p>}
                {add && <p className="mb-4">Find your whiskey first, then tap Add.</p>}
                <SearchBox
                    label="Search by name, brand or distillery"
                    q={q}
                    address={(q) => catalogAddress(searchedFor(loaded, q))}
                    onType={setTyped}
                    addsStep={addsStep}
                />
                <CatalogControls
                    wanted={wanted}
                    filtered={countFilters(filters) > 0}
                    count={
                        <p
                            role="status"
                            data-testid="result-count"
                            className="text-sm wrap-anywhere text-muted-foreground"
                        >
                            {describeCount(asked, products.total)}
                        </p>
                    }
                />
                {products.total > 0 && (
                    <ul data-testid="results" className="mt-3 rounded-lg border-2 bg-panel">
                        {products.data.map((product) => (
                            <Result
                                key={product.id}
                                product={product}
                                mine={mine[product.id]}
                                myRating={myRatings[product.id]}
                                rate={rate}
                                add={add}
                            />
                        ))}
                    </ul>
                )}
                {products.total === 0 && narrowed && <NoResults asked={asked} wanted={wanted} />}
                <PageLinks
                    label="Pages of results"
                    page={products.current_page}
                    last={products.last_page}
                    // While another choice loads, the page numbers are still those of the old list.
                    address={(page) => catalogAddress(wanted, isShown ? page : 1)}
                />
                {(products.total > 0 || !q) && (
                    <p className="mt-4 text-sm text-muted-foreground">
                        Can't find it?{' '}
                        <Link href={addAddress(q)} className="inline-flex min-h-11 items-center underline">
                            Add a missing whiskey
                        </Link>
                    </p>
                )}
            </div>
        </AppLayout>
    );
}
