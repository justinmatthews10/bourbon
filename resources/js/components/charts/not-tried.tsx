import { EmptyChart, ListCard } from '@/components/charts/chart-card';
import { describeRest, WhiskeyRow } from '@/components/charts/whiskey-list';
import { statusNames } from '@/lib/shelf';
import type { AnalyticsProps, NotTried } from '@/types/analytics';

const card = { id: 'not-tried', title: 'Not tried yet' };

function summarize(notRated: number, onShelf: number) {
    if (onShelf === 1) return "The one whiskey in your stash isn't rated yet.";

    return `${notRated} of your ${onShelf} whiskeys ${notRated === 1 ? "isn't" : "aren't"} rated yet.`;
}

export function NotTriedList({
    notTried: { whiskeys: lines, total, on_shelf: onShelf },
    whiskeys,
}: {
    notTried: NotTried;
    whiskeys: AnalyticsProps['whiskeys'];
}) {
    if (onShelf === 0) return <EmptyChart {...card} line="Add a bottle to see what you haven't tried." />;
    if (total === 0) return <EmptyChart {...card} line="You've rated every whiskey in your stash." />;

    return (
        <ListCard {...card} summary={summarize(total, onShelf)} note={describeRest(lines.length, total)}>
            <ul>
                {lines.map(({ id, is_open: isOpen }) => (
                    <WhiskeyRow key={id} whiskey={whiskeys[id]}>
                        {isOpen && <p data-testid="open">{statusNames.open}</p>}
                    </WhiskeyRow>
                ))}
            </ul>
        </ListCard>
    );
}
