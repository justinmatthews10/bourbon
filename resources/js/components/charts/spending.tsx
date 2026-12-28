import { ChartCard, EmptyChart } from '@/components/charts/chart-card';
import { ColumnChart } from '@/components/charts/column-chart';
import { count } from '@/lib/count';
import { money } from '@/lib/money';
import type { Spending } from '@/types/analytics';

const card = { id: 'spending', title: 'Spending by month' };

// The server sends the first day of a month, which is still the month before in some time zones.
const written = (format: Intl.DateTimeFormatOptions) => {
    const names = new Intl.DateTimeFormat('en-US', { ...format, timeZone: 'UTC' });

    return (month: string) => names.format(new Date(`${month}T00:00:00Z`));
};
const inFull = written({ month: 'long', year: 'numeric' });
const long = written({ month: 'long' });
const short = written({ month: 'short' });

export function SpendingChart({ spending: { chart, not_counted: notCounted } }: { spending: Spending }) {
    const note = notCounted > 0 && `Not counted: ${count(notCounted, 'bottle')} without a price or a purchase date.`;
    if (!chart) {
        return (
            <EmptyChart {...card} line="Add prices and purchase dates to see your spending over time." note={note} />
        );
    }

    const { months, highest } = chart;
    const most = highest === null ? null : months[highest];

    return (
        <ChartCard
            {...card}
            summary={
                most
                    ? `You spent the most in ${long(most.month)} (${money(most.spent)}).`
                    : 'You spent nothing in the last 12 months.'
            }
            note={note}
            table={{
                head: ['Month', 'Spent', 'Bottles'],
                rows: months.map(({ month, spent, bottles }) => [inFull(month), money(spent), String(bottles)]),
            }}
        >
            <ColumnChart
                name="Spending in each of the last 12 months"
                accent={highest}
                columns={months.map(({ month, spent, bottles }, place) => ({
                    tick: short(month),
                    name: inFull(month),
                    size: Number(spent),
                    value: `${money(spent)}, ${count(bottles, 'bottle')}`,
                    label: place === highest ? money(spent) : undefined,
                }))}
            />
        </ChartCard>
    );
}
