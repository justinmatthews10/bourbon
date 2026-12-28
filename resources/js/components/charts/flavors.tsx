import { ChartCard, EmptyChart } from '@/components/charts/chart-card';
import { RankedBars } from '@/components/charts/ranked-bars';
import type { Flavors } from '@/types/analytics';

const id = 'flavors';
const title = 'What you love tastes like';
const list = new Intl.ListFormat('en-US');

export function FlavorsChart({ flavors: { chart, loved, tagged } }: { flavors: Flavors }) {
    const note = tagged < loved && `${tagged} of ${loved} top-rated tastings have tags.`;
    if (!chart)
        return (
            <EmptyChart
                id={id}
                title={title}
                line="Rate 3 bourbons 4 stars or more and add flavor tags to see what you love."
                note={note}
            />
        );

    const flavors = chart.map(({ name, tastings, percent }) => ({
        name,
        tastings,
        share: `${percent}%`,
        of: `${tastings} of ${loved} tastings`,
    }));
    const [{ tastings: most, share }] = flavors;
    const top = flavors.filter(({ tastings }) => tastings === most).map(({ name }) => name);

    return (
        <ChartCard
            id={id}
            title={title}
            summary={`${list.format(top)} ${top.length === 1 ? 'is' : 'are each'} in ${share} of the tastings you rated 4 stars or more.`}
            note={note}
            table={{
                head: ['Flavor', 'Share', 'How many'],
                rows: flavors.map(({ name, share, of }) => [name, share, of]),
            }}
        >
            <RankedBars
                name="Flavors of the tastings you rated 4 stars or more"
                bars={flavors.map(({ name, tastings, share, of }) => ({
                    name,
                    size: tastings,
                    label: share,
                    value: `${share}, ${of}`,
                }))}
            />
        </ChartCard>
    );
}
