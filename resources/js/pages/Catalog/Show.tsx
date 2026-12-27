import { usePage } from '@inertiajs/react';
import * as React from 'react';

import { BottleImage } from '@/components/bottle-image';
import { MyBottles } from '@/components/my-bottles';
import { MyTastings } from '@/components/my-tastings';
import { Rarity, rarityColor } from '@/components/rarity';
import { ReviewBadge } from '@/components/review-badge';
import { ShelfBar } from '@/components/shelf-bar';
import { AppLayout } from '@/layouts/app-layout';
import { describeAge, releaseKinds, styleNames } from '@/lib/bourbon';
import { cn } from '@/lib/utils';
import type { PriceRange, Product, Release } from '@/types';
import type { OnShelf } from '@/types/shelf';
import type { TastingHistory } from '@/types/tasting';

interface Mashbill {
    corn: number;
    rye: number;
    wheat: number;
    barley: number;
}

interface PhotoCredit {
    credit: string;
    source_url: string | null;
    license: string;
    license_url: string | null;
}

interface ProductDetails extends Product {
    distillery: string;
    /** `null` means undisclosed. */
    mashbill: Mashbill | null;
    price_range: PriceRange | null;
    description: string | null;
    aliases: string[];
    releases: Release[];
    photo_credit: PhotoCredit | null;
    rejection_reason: string | null;
}

const priceWords = { $: 'lowest', $$: 'second lowest', $$$: 'second highest', $$$$: 'highest' };

function describeMashbill(mashbill: Mashbill | null) {
    if (!mashbill) return 'Undisclosed';

    return (['corn', 'rye', 'wheat', 'barley'] as const)
        .filter((grain) => mashbill[grain] > 0)
        .map((grain) => `${mashbill[grain]}% ${grain}`)
        .join(', ');
}

function Fact({ label, children }: { label: string; children: React.ReactNode }) {
    return (
        <div className="flex flex-wrap gap-x-2">
            <dt className="text-muted-foreground">{label}</dt>
            <dd className="min-w-0 wrap-anywhere">{children}</dd>
        </div>
    );
}

function Releases({ product }: { product: ProductDetails }) {
    if (product.releases.length === 0) return null;

    return (
        <section data-testid="releases" className="mt-4 border-t pt-4">
            <h2 className="font-medium text-tip-gold">Releases</h2>
            <ul className="mt-2 grid gap-2">
                {product.releases.map(({ id, kind, label, proof, availability }) => (
                    <li key={id} className="wrap-anywhere">
                        {label}
                        <span className="block text-sm text-muted-foreground">
                            {releaseKinds[kind]} · {proof ?? product.proof} proof
                            {availability && (
                                <>
                                    {' · '}
                                    <Rarity availability={availability} />
                                </>
                            )}
                        </span>
                    </li>
                ))}
            </ul>
        </section>
    );
}

function Tooltip({ product }: { product: ProductDetails }) {
    const { availability } = product;

    return (
        <div className="min-w-0 rounded-lg border-2 bg-tip">
            {/* The panel is dark in light mode too, so everything on it uses the dark colors. */}
            <div data-testid="bourbon" className="dark p-4 text-tip-ink">
                <h1
                    className={cn(
                        'font-display text-xl font-medium wrap-anywhere max-lg:hidden',
                        availability && rarityColor(availability),
                    )}
                >
                    {product.name}
                </h1>
                {availability && <Rarity availability={availability} />}
                {product.styles.length > 0 && <p>{product.styles.map((style) => styleNames[style]).join(', ')}</p>}
                <p>
                    {product.proof} proof · {describeAge(product.age_years)}
                </p>
                <dl className="mt-4 grid gap-1 border-t pt-4">
                    <Fact label="Brand">{product.brand}</Fact>
                    <Fact label="Distillery">{product.distillery}</Fact>
                    {/* Nobody asked for it yet while a suggestion waits, so "Undisclosed" would be a guess. */}
                    {(product.mashbill || !product.review) && (
                        <Fact label="Mashbill">{describeMashbill(product.mashbill)}</Fact>
                    )}
                    {product.price_range && (
                        <Fact label="Price range">
                            <span aria-hidden="true">{product.price_range}</span>
                            <span className="sr-only">{priceWords[product.price_range]} of four</span>
                        </Fact>
                    )}
                    {product.aliases.length > 0 && <Fact label="Also called">{product.aliases.join(', ')}</Fact>}
                </dl>
                {product.description && (
                    <p className="mt-4 border-t pt-4 wrap-anywhere text-tip-gold italic">{product.description}</p>
                )}
                <Releases product={product} />
                {availability === 'everyday' && (
                    <p className="mt-4 text-sm text-muted-foreground">Sell price: none. This app doesn't do trading.</p>
                )}
            </div>
        </div>
    );
}

function OutsideLink({ href, children }: { href: string; children: React.ReactNode }) {
    return (
        <a
            href={href}
            target="_blank"
            rel="noreferrer noopener"
            className="inline-flex min-h-11 items-center underline wrap-anywhere"
        >
            {children}
            <span className="sr-only"> (opens in a new tab)</span>
        </a>
    );
}

function Credit({ photo }: { photo: PhotoCredit }) {
    return (
        <p data-testid="photo-credit" className="flex flex-wrap items-center justify-center gap-x-2">
            {photo.source_url ? (
                <OutsideLink href={photo.source_url}>Photo: {photo.credit}</OutsideLink>
            ) : (
                <span>Photo: {photo.credit}</span>
            )}
            {photo.license_url ? (
                <OutsideLink href={photo.license_url}>{photo.license}</OutsideLink>
            ) : (
                <span>{photo.license}</span>
            )}
        </p>
    );
}

function ReviewNotice({ product }: { product: ProductDetails }) {
    if (!product.review) return null;

    return (
        <section data-testid="review-notice" className="rounded-lg border bg-panel p-4">
            <ReviewBadge review={product.review} />
            <p className="mt-2">
                {product.review === 'pending'
                    ? "Only you can see this bourbon until it's approved."
                    : 'Only you can see this bourbon.'}
            </p>
            {product.rejection_reason && (
                <p className="mt-2 wrap-anywhere whitespace-pre-line">Reason: {product.rejection_reason}</p>
            )}
        </section>
    );
}

interface ShowProps {
    product: ProductDetails;
    mine: OnShelf;
    tastings: TastingHistory;
}

/** On phones the page starts with this. The item panel, with the name on it, comes further down. */
function NameAndPicture({ product }: { product: ProductDetails }) {
    return (
        <header className="flex items-center gap-3 lg:hidden">
            <BottleImage product={product} small className="h-20 w-12 shrink-0" />
            <div className="min-w-0">
                <h1 className="font-display text-xl font-medium wrap-anywhere">{product.name}</h1>
                {product.brand !== product.name && (
                    <p className="text-sm wrap-anywhere text-muted-foreground">{product.brand}</p>
                )}
            </div>
        </header>
    );
}

function Facts({ product }: { product: ProductDetails }) {
    return (
        <div className="grid gap-4 lg:order-first lg:grid-cols-[18rem_minmax(0,1fr)] lg:items-start lg:gap-8">
            <Tooltip product={product} />
            <div className="min-w-0 text-center text-sm text-muted-foreground lg:order-first">
                {/* A phone shows our drawing beside the name already. A photo is worth seeing in full. */}
                <BottleImage
                    product={product}
                    className={cn('mx-auto h-56 w-full lg:h-96', !product.photo_url && 'max-lg:hidden')}
                />
                {product.photo_credit ? (
                    <Credit photo={product.photo_credit} />
                ) : (
                    <p className="lg:mt-2">Our drawing, not the real bottle.</p>
                )}
            </div>
        </div>
    );
}

/** Turning pages in one list leaves the other where it is. */
const pageAddress = (product: number, bottles: number, tastings: number) => {
    const query = new URLSearchParams({
        ...(bottles > 1 && { bottles: String(bottles) }),
        ...(tastings > 1 && { tastings: String(tastings) }),
    }).toString();

    return `/catalog/${product}${query && `?${query}`}`;
};

export default function CatalogShow({ product, mine, tastings }: ShowProps) {
    const { url } = usePage();
    const [rating, setRating] = React.useState(() => new URLSearchParams(url.split('?')[1]).get('rate') === 'true');
    const cameToRate = React.useRef(rating);
    const tastingsHeading = React.useRef<HTMLHeadingElement>(null);

    React.useEffect(() => {
        if (cameToRate.current) tastingsHeading.current?.focus();
    }, []);

    const rate = () => {
        setRating(true);
        tastingsHeading.current?.focus();
    };
    const facts = <Facts key="facts" product={product} />;

    return (
        <AppLayout title={product.name} tabBarAtEnd>
            <div className="mx-auto grid max-w-[720px] gap-4 lg:max-w-4xl">
                <NameAndPicture product={product} />
                <ReviewNotice product={product} />
                <ShelfBar product={product} mine={mine} onRate={rate} />
                <div className="grid gap-4">
                    {/* Their own things come first on a phone. On a wide screen the facts always do. */}
                    {!mine.state && facts}
                    <MyBottles mine={mine} address={(page) => pageAddress(product.id, page, tastings.page)} />
                    <MyTastings
                        product={product}
                        tastings={tastings}
                        rating={rating}
                        onRate={rate}
                        onStop={() => setRating(false)}
                        heading={tastingsHeading}
                        address={(page) => pageAddress(product.id, mine.page, page)}
                    />
                    {mine.has_history && mine.state !== 'wishlist' && (
                        <p className="text-sm text-muted-foreground">
                            To take it off your shelf, remove its bottles and tastings first.
                        </p>
                    )}
                    {mine.state && facts}
                </div>
            </div>
        </AppLayout>
    );
}
