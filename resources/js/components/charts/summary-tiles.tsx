import { Link } from '@inertiajs/react';
import type { ReactNode } from 'react';

import { EmptyChart } from '@/components/charts/chart-card';
import { Button } from '@/components/ui/button';
import { count } from '@/lib/count';
import { money, moneyWithCents } from '@/lib/money';
import type { Summary } from '@/types/analytics';

const title = 'Your collection';

export function SummaryTiles({ summary }: { summary: Summary | null }) {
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
    const noPaid = sealed + open ? 'No prices yet' : 'Nothing on your shelf now';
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
            <dl className="grid gap-5 sm:grid-cols-3">
                <Tile id="paid" label="Paid for what's on your shelf" notCounted={summary.paid_not_counted}>
                    {paid === null ? <InWords>{noPaid}</InWords> : <Figure>{money(paid)}</Figure>}
                </Tile>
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
        </section>
    );
}

interface TileProps {
    /** For the tests. */
    id: string;
    label: string;
    hint?: string;
    /** How many have no price. */
    notCounted?: number;
    /** What those are. */
    kind?: string;
    children: ReactNode;
}

/** The figure comes first to the eye, so the figures line up however long the labels are. */
function Tile({ id, label, hint, notCounted = 0, kind = 'bottle', children }: TileProps) {
    return (
        <div data-testid={id} className="flex min-w-0 flex-col gap-1">
            <dt className="text-sm">{label}</dt>
            <dd data-testid="figure" className="order-first flex min-h-8 items-end">
                {children}
            </dd>
            {hint && <dd className="text-sm text-muted-foreground">{hint}</dd>}
            {notCounted > 0 && (
                <dd data-testid="note" className="text-sm text-muted-foreground">
                    Not counted: {count(notCounted, kind)} without a price.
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
