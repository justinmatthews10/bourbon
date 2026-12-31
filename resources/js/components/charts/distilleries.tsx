import { ChartCard, EmptyChart } from '@/components/charts/chart-card';
import { RankedBars } from '@/components/charts/ranked-bars';
import { count } from '@/lib/count';
import { describeMost } from '@/lib/describe-most';
import type { Distilleries } from '@/types/analytics';

const card = { id: 'distilleries', title: 'Top distilleries' };

export function DistilleriesChart({ distilleries: { chart } }: { distilleries: Distilleries }) {
    if (!chart) return <EmptyChart {...card} line="Add 3 bottles to see your top distilleries." />;

    const { distilleries, tied, bought_in: boughtIn } = chart;
    const all = boughtIn ? [...distilleries, { name: 'Bought in or undisclosed', ...boughtIn }] : distilleries;
    const bars = all.map(({ name, bottles, stars }) => ({
        name,
        bottles,
        rating: stars === null ? 'not rated' : `your stars: ${Number(stars)}`,
        stars: stars === null ? 'Not rated' : String(Number(stars)),
    }));

    return (
        <ChartCard
            {...card}
            summary={
                tied > 0
                    ? describeMost(['top distillery', 'top distilleries', 'distilleries'], distilleries, tied)
                    : 'Every bottle in your stash is bought in or undisclosed.'
            }
            note={
                boughtIn &&
                'Not ranked: bought in or undisclosed. The brand got the whiskey elsewhere, or keeps the maker to itself.'
            }
            table={{
                head: ['Distillery', 'Bottles', 'Your stars'],
                rows: bars.map(({ name, bottles, stars }) => [name, String(bottles), stars]),
            }}
        >
            <RankedBars
                name="Bottles in your stash by distillery"
                bars={bars.map(({ name, bottles, rating }) => ({
                    name,
                    detail: rating,
                    size: bottles,
                    label: String(bottles),
                    value: `${count(bottles, 'bottle')}, ${rating}`,
                }))}
            />
        </ChartCard>
    );
}
