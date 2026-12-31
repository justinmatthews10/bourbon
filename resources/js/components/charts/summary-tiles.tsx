import { Link } from '@inertiajs/react';
import type { ReactNode } from 'react';

import { EmptyChart } from '@/components/charts/chart-card';
import { OutsideLink } from '@/components/outside-link';
import { Button } from '@/components/ui/button';
import { count } from '@/lib/count';
import { describeDay } from '@/lib/dates';
import { money, moneyWithCents } from '@/lib/money';
import type { AtStorePrices, Summary } from '@/types/analytics';

const title = 'Your collection';

interface SummaryTilesProps {
    summary: Summary | null;
    atStorePrices: AtStorePrices;
}

export function SummaryTiles({ summary, atStorePrices }: SummaryTilesProps) {
    if (!summary) {
        return (
            <EmptyChart id="summary" title={title} line="Add a bottle to see your collection summary.">
                <Button asChild size="touch" className="self-start">
                    <Link href="/catalog">Browse the catalog</Link>
                </Button>
            </EmptyChart>
        );
    }

    const { sealed, open, finished, paid, per_pour: perPour } = summary;
    const noPaid = sealed + open ? 'No prices yet' : 'Nothing in your stash now';
    const noPerPour = open ? 'No prices yet' : 'No open bottles now';

    return (
        <section
            aria-labelledby="summary"
            data-testid="summary"
            className="flex min-w-0 flex-col gap-3 rounded-lg border-2 bg-panel p-4"
        >
            <h2 id="summary" className="text-lg font-medium">
                {title}
            </h2>
            <dl className="grid gap-5 sm:grid-cols-2">
                <Tile id="paid" label="Paid for what's in your stash" notCounted={summary.paid_not_counted}>
                    {paid === null ? <InWords>{noPaid}</InWords> : <Figure>{money(paid)}</Figure>}
                </Tile>
                <StorePricesTile onShelf={sealed + open} {...atStorePrices} />
                <Tile id="bottles" label="Bottles">
                    <span className="flex flex-wrap gap-x-4">
                        <Bottles number={sealed} status="Sealed" />
                        <Bottles number={open} status="Open" />
                        <Bottles number={finished} status="Finished" />
                    </span>
                </Tile>
                <Tile
                    id="per-pour"
                    label="Average cost per pour of your open bottles"
                    hint="A pour is 1.5 oz."
                    notCounted={summary.per_pour_not_counted}
                    kind="open bottle"
                >
                    {perPour === null ? <InWords>{noPerPour}</InWords> : <Figure>{moneyWithCents(perPour)}</Figure>}
                </Tile>
            </dl>
            {atStorePrices.oldest_price_on && <PriceSource oldest={atStorePrices.oldest_price_on} />}
        </section>
    );
}

function StorePricesTile({
    onShelf,
    total,
    own_values: own,
    not_counted: notCounted,
}: AtStorePrices & { onShelf: number }) {
    const tile = { id: 'at-store-prices', label: 'At store prices' };
    if (!onShelf) {
        return (
            <Tile {...tile}>
                <InWords>Nothing in your stash now</InWords>
            </Tile>
        );
    }
    if (total === null) {
        return (
            <Tile {...tile} hint="None of your bottles has a store price yet. You can add your own value to a bottle.">
                <InWords>No prices yet</InWords>
            </Tile>
        );
    }

    return (
        <Tile
            {...tile}
            hint={own ? `Includes your own value for ${count(own, 'bottle')}.` : undefined}
            notCounted={notCounted}
            missing="a store price"
        >
            <Figure>About {money(total)}</Figure>
        </Tile>
    );
}

/** The license of the list asks for the credit. */
const PriceSource = ({ oldest }: { oldest: string }) => (
    <p data-testid="price-source" className="text-sm text-muted-foreground">
        Store prices are estimates, adjusted to each bottle's size. Most are based on{' '}
        <OutsideLink inText href="https://data.iowa.gov/catalog/dataset/1029">
            Iowa Liquor Products
        </OutsideLink>{' '}
        by the State of Iowa (
        <OutsideLink inText href="https://creativecommons.org/licenses/by/4.0/">
            CC BY 4.0
        </OutsideLink>
        ). The oldest one here is from {describeDay(oldest)}.
    </p>
);

interface TileProps {
    /** For the tests. */
    id: string;
    label: string;
    hint?: string;
    /** How many aren't in the figure. */
    notCounted?: number;
    /** What those don't have. */
    missing?: string;
    /** What those are. */
    kind?: string;
    children: ReactNode;
}

/** The figure comes first to the eye, so the figures line up however long the labels are. */
function Tile({ id, label, hint, notCounted = 0, missing = 'a price', kind = 'bottle', children }: TileProps) {
    return (
        <div data-testid={id} className="flex min-w-0 flex-col gap-1">
            <dt className="text-sm">{label}</dt>
            <dd data-testid="figure" className="order-first flex min-h-8 items-end">
                {children}
            </dd>
            {hint && <dd className="text-sm text-muted-foreground">{hint}</dd>}
            {notCounted > 0 && (
                <dd data-testid="note" className="text-sm text-muted-foreground">
                    Not counted: {count(notCounted, kind)} without {missing}.
                </dd>
            )}
        </div>
    );
}

const Figure = ({ children }: { children: ReactNode }) => (
    <span className="text-2xl font-medium wrap-anywhere">{children}</span>
);

const InWords = ({ children }: { children: ReactNode }) => <span className="font-medium">{children}</span>;

const Bottles = ({ number, status }: { number: number; status: string }) => (
    <span className="whitespace-nowrap">
        <Figure>{number}</Figure> {status}
    </span>
);
