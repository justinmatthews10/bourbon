import { ChartCard, EmptyChart } from '@/components/charts/chart-card';
import { RankedBars } from '@/components/charts/ranked-bars';
import { availabilities, Pips, rarityWord } from '@/components/rarity';
import { count } from '@/lib/count';
import { describeMost } from '@/lib/describe-most';
import type { Rarities } from '@/types/analytics';

const card = { id: 'rarity-mix', title: 'Rarity mix' };

export function RarityMixChart({ rarities: { chart, not_counted: notCounted } }: { rarities: Rarities }) {
    const note = notCounted > 0 && `Not counted: ${count(notCounted, 'bottle')} of a whiskey without a rarity.`;
    if (!chart) return <EmptyChart {...card} line="Add 3 bottles to see your rarity mix." note={note} />;

    const bars = availabilities.map((availability, place) => ({
        availability,
        name: rarityWord(availability),
        bottles: chart[place],
    }));

    return (
        <ChartCard
            {...card}
            summary={describeMost(['most common rarity', 'most common rarities', 'rarities'], bars)}
            note={note}
            table={{ head: ['Rarity', 'Bottles'], rows: bars.map(({ name, bottles }) => [name, String(bottles)]) }}
        >
            <RankedBars
                name="Bottles on your shelf by rarity"
                bars={bars.map(({ availability, name, bottles }) => ({
                    name,
                    detail: <Pips availability={availability} />,
                    size: bottles,
                    label: String(bottles),
                    value: count(bottles, 'bottle'),
                }))}
            />
        </ChartCard>
    );
}
