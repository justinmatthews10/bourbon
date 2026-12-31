import { ChartCard, EmptyChart } from '@/components/charts/chart-card';
import { RankedBars } from '@/components/charts/ranked-bars';
import { styleNames } from '@/lib/bourbon';
import { count } from '@/lib/count';
import { describeMost } from '@/lib/describe-most';
import type { Styles } from '@/types/analytics';

const card = { id: 'style-mix', title: 'Style mix' };

export function StyleMixChart({ styles: { chart, counted, not_counted: notCounted } }: { styles: Styles }) {
    const missing = notCounted > 0 && `Not counted: ${count(notCounted, 'bottle')} of a whiskey without a style.`;
    if (!chart) return <EmptyChart {...card} line="Add 3 bottles to see your style mix." note={missing} />;

    const bars = chart
        .map(({ style, bottles }) => ({ name: styleNames[style], bottles }))
        .sort((one, other) => other.bottles - one.bottles || one.name.localeCompare(other.name, 'en-US'));
    const total = bars.reduce((sum, { bottles }) => sum + bottles, 0);
    const overlap =
        total > counted &&
        `These add up to more than the ${count(counted, 'bottle')} counted, because a bottle with several styles counts once in each.`;

    return (
        <ChartCard
            {...card}
            summary={describeMost(['most common style', 'most common styles', 'styles'], bars)}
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
                name="Bottles in your stash by style"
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
