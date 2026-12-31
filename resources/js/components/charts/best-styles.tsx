import { ChartCard, EmptyChart } from '@/components/charts/chart-card';
import { RankedBars } from '@/components/charts/ranked-bars';
import { styleNames } from '@/lib/bourbon';
import { count } from '@/lib/count';
import type { BestStyles } from '@/types/analytics';

const card = { id: 'best-styles', title: 'Best-rated styles' };
const MOST_STARS = 5;
const inWords = new Intl.ListFormat('en-US');

interface Bar {
    name: string;
    place: number;
    stars: number;
    whiskeys: number;
}

export function BestStylesChart({ styles: { chart, not_counted: notCounted } }: { styles: BestStyles }) {
    const note = notCounted > 0 && `Not counted: ${count(notCounted, 'rated whiskey')} without a style.`;
    if (!chart)
        return <EmptyChart {...card} line="Rate a few more whiskeys to see which styles you like best." note={note} />;

    const bars = chart
        .map(({ style, stars, ...line }) => ({ ...line, name: styleNames[style], stars: Number(stars) }))
        .sort(
            (one, other) =>
                one.place - other.place || other.whiskeys - one.whiskeys || one.name.localeCompare(other.name, 'en-US'),
        );

    return (
        <ChartCard
            {...card}
            summary={summarize(bars)}
            note={note}
            table={{
                head: ['Style', 'Your stars', 'Whiskeys'],
                rows: bars.map(({ name, stars, whiskeys }) => [name, String(stars), String(whiskeys)]),
            }}
        >
            <RankedBars
                name="Your average stars by style"
                full={MOST_STARS}
                bars={bars.map(({ name, stars, whiskeys }) => ({
                    name,
                    detail: `from ${count(whiskeys, 'whiskey')}`,
                    size: stars,
                    label: String(stars),
                    value: `${count(stars, 'star')}, from ${count(whiskeys, 'whiskey')}`,
                }))}
            />
        </ChartCard>
    );
}

function summarize(bars: Bar[]) {
    const [{ stars, whiskeys }] = bars;
    const names = bars.filter(({ place }) => place === 1).map(({ name }) => name);
    if (names.length === 1)
        return `You rate ${names[0]} best: ${count(stars, 'star')}, from ${count(whiskeys, 'whiskey')}.`;
    if (names.length > 3) return `${names.length} styles are tied for the best, with ${count(stars, 'star')} each.`;

    return `You rate ${inWords.format(names)} best: ${count(stars, 'star')} each.`;
}
