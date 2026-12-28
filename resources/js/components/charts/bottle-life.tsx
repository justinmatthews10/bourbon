import { Link } from '@inertiajs/react';

import { ChartCard, EmptyChart } from '@/components/charts/chart-card';
import { ColumnChart } from '@/components/charts/column-chart';
import { count } from '@/lib/count';
import { describeDay } from '@/lib/dates';
import type { BottleLife } from '@/types/analytics';

const card = { id: 'bottle-life', title: 'How long an open bottle lasts' };

/** In the order of `bins`. */
const ranges = [
    { tick: 'Under 1', name: 'Under 1 month (under 30 days)' },
    { tick: '1–3', name: '1–3 months (30–89 days)' },
    { tick: '3–6', name: '3–6 months (90–179 days)' },
    { tick: '6–12', name: '6–12 months (180–364 days)' },
    { tick: '12+', name: '12 months or more (365 days or more)' },
];

function LongestOpen({ bottle }: { bottle: NonNullable<BottleLife['longest_open']> }) {
    return (
        <p data-testid="longest-open" className="wrap-anywhere">
            Open the longest:{' '}
            <Link href={`/catalog/${bottle.product_id}`} className="font-medium text-primary underline">
                {bottle.name}
            </Link>
            , since {describeDay(bottle.opened_on)}{' '}
            <span className="whitespace-nowrap">({count(bottle.days, 'day')}).</span>
        </p>
    );
}

export function BottleLifeChart({ bottleLife }: { bottleLife: BottleLife }) {
    const { chart, not_counted: notCounted, longest_open: longestOpen } = bottleLife;
    const note = notCounted > 0 && `Not counted: ${count(notCounted, 'finished bottle')} without an opened date.`;
    const longest = longestOpen && <LongestOpen bottle={longestOpen} />;

    if (!chart)
        return (
            <EmptyChart {...card} line="Finish 3 bottles to see how long yours last." note={note}>
                {longest}
            </EmptyChart>
        );

    const columns = ranges.map((range, place) => ({
        ...range,
        size: chart.bins[place],
        value: count(chart.bins[place], 'bottle'),
        label: String(chart.bins[place]),
    }));

    return (
        <ChartCard
            {...card}
            summary={
                <>
                    <span className="block text-3xl font-medium">{count(chart.median_days, 'day')}</span> from opening
                    to finishing, for a typical bottle of yours
                </>
            }
            note={note}
            table={{ head: ['Time open', 'Bottles'], rows: columns.map(({ name, label }) => [name, label]) }}
        >
            <div>
                <ColumnChart name="Finished bottles by how long they were open" columns={columns} />
                <p className="pt-1 text-center text-xs text-muted-foreground">Months open</p>
            </div>
            {longest}
        </ChartCard>
    );
}
