import { EmptyChart, ListCard } from '@/components/charts/chart-card';
import { describeRest, WhiskeyRow } from '@/components/charts/whiskey-list';
import { describeStars } from '@/components/stars';
import { count } from '@/lib/count';
import { money } from '@/lib/money';
import type { AnalyticsProps, BuyAgain } from '@/types/analytics';

const card = { id: 'buy-again', title: 'Buy again' };

function describeLeft({ on_shelf: left, had_bottle: hadBottle }: BuyAgain['whiskeys'][number]) {
    if (left > 0) return `${left} left`;

    return hadBottle ? 'None left' : 'Not in your stash';
}

export function BuyAgainList({
    buyAgain: { whiskeys: lines, total },
    whiskeys,
}: {
    buyAgain: BuyAgain;
    whiskeys: AnalyticsProps['whiskeys'];
}) {
    if (total === 0)
        return <EmptyChart {...card} line="Whiskeys you rate 4 stars or more show up here when you're running low." />;

    return (
        <ListCard
            {...card}
            summary={`${count(total, 'whiskey')} you rate 4 stars or more ${total === 1 ? 'is' : 'are'} down to one bottle or none.`}
            note={describeRest(lines.length, total)}
        >
            <ul>
                {lines.map((line) => (
                    <WhiskeyRow key={line.id} whiskey={whiskeys[line.id]}>
                        <p data-testid="left">
                            {describeLeft(line)}
                            {line.last_paid !== null && ` · Last paid ${money(line.last_paid)}`}
                        </p>
                        <p className="text-sm">Your average: {describeStars(Number(line.stars))}</p>
                    </WhiskeyRow>
                ))}
            </ul>
        </ListCard>
    );
}
