import { usePage } from '@inertiajs/react';

import { ChartCard, EmptyChart } from '@/components/charts/chart-card';
import { RankedBars } from '@/components/charts/ranked-bars';
import { styleNames } from '@/lib/bourbon';
import { count } from '@/lib/count';
import type { AnalyticsProps, Styles } from '@/types/analytics';

const card = { id: 'style-mix', title: 'Style mix' };
const inWords = new Intl.ListFormat('en-US');

interface Bar {
    name: string;
    bottles: number;
}

export function StyleMixChart({ styles: { chart, not_counted: notCounted } }: { styles: Styles }) {
    const { summary } = usePage<Pick<AnalyticsProps, 'summary'>>().props;
    const missing = notCounted > 0 && `Not counted: ${count(notCounted, 'bottle')} of a whiskey without a style.`;
    if (!chart) return <EmptyChart {...card} line="Add 3 bottles to see your style mix." note={missing} />;

    const bars = chart
        .map(({ style, bottles }) => ({ name: styleNames[style], bottles }))
        .sort((one, other) => other.bottles - one.bottles || one.name.localeCompare(other.name, 'en-US'));
    const counted = summary ? summary.sealed + summary.open - notCounted : 0;
    const total = bars.reduce((sum, { bottles }) => sum + bottles, 0);
    const overlap =
        total > counted &&
        `These add up to more than the ${count(counted, 'bottle')} counted, because a bottle with several styles counts once in each.`;

    return (
        <ChartCard
            {...card}
            summary={mostCommon(bars)}
            note={
                (overlap || missing) && (
                    <>
                        {overlap && <span className="block">{overlap}</span>}
                        {missing && <span className="block">{missing}</span>}
                    </>
                )
            }
            table={{ head: ['Style', 'Bottles'], rows: bars.map(({ name, bottles }) => [name, String(bottles)]) }}
        >
            <RankedBars
                name="Bottles on your shelf by style"
                bars={bars.map(({ name, bottles }) => ({
                    name,
                    size: bottles,
                    label: String(bottles),
                    value: count(bottles, 'bottle'),
                }))}
            />
        </ChartCard>
    );
}

function mostCommon(bars: Bar[]) {
    const { bottles } = bars[0];
    const names = bars.filter((bar) => bar.bottles === bottles).map(({ name }) => name);
    const number = count(bottles, 'bottle');
    if (names.length === 1) return `Your most common style is ${names[0]}, with ${number}.`;
    if (names.length > 3) return `${names.length} styles are tied for the most, with ${number} each.`;

    return `Your most common styles are ${inWords.format(names)}, with ${number} each.`;
}
