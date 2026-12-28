import type { ReactNode } from 'react';

import { ChartCard, EmptyChart } from '@/components/charts/chart-card';
import { ColumnChart } from '@/components/charts/column-chart';
import { count } from '@/lib/count';
import type { Proof } from '@/types/analytics';

const card = { id: 'proof', title: 'Proof of your bottles' };

/** In the order of `bins`. */
const ranges = ['Under 90', '90–99', '100–109', '110–119', '120–129', '130+'];

const inSentence = (bin: number) => ranges[bin].toLowerCase();

function summarize({ bins, best_rated: best }: NonNullable<Proof['chart']>): ReactNode {
    if (best)
        return (
            <>
                Your best-rated range: {inSentence(best.bin)} proof ({best.stars}
                <span aria-hidden="true">★</span>
                <span className="sr-only"> stars</span>).
            </>
        );

    const bottles = bins.reduce((sum, some) => sum + some, 0);
    const lowest = bins.findIndex((some) => some > 0);
    const highest = bins.findLastIndex((some) => some > 0);

    return lowest === highest
        ? `The ${bottles} bottles on your shelf are all ${inSentence(lowest)} proof.`
        : `The ${bottles} bottles on your shelf go from ${inSentence(lowest)} to ${inSentence(highest)} proof.`;
}

export function ProofChart({ proof: { chart } }: { proof: Proof }) {
    if (!chart) return <EmptyChart {...card} line="Add 5 bottles to see your proof spread." />;

    const { bins, best_rated: best } = chart;
    const columns = ranges.map((range, bin) => ({
        tick: range,
        name: `${range} proof`,
        size: bins[bin],
        value: count(bins[bin], 'bottle'),
        label: String(bins[bin]),
    }));

    return (
        <ChartCard
            {...card}
            summary={summarize(chart)}
            table={{ head: ['Proof', 'Bottles'], rows: columns.map(({ name, label }) => [name, label]) }}
        >
            <div>
                {/* A range without a bottle has no column to highlight, so the others keep their color. */}
                <ColumnChart
                    name="Bottles on your shelf by proof"
                    columns={columns}
                    accent={best && bins[best.bin] > 0 ? best.bin : null}
                />
                <p className="pt-1 text-center text-xs text-muted-foreground">Proof</p>
            </div>
        </ChartCard>
    );
}
