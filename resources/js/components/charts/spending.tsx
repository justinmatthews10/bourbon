import { EmptyChart } from '@/components/charts/chart-card';
import type { Spending } from '@/types/analytics';

export function SpendingChart({ spending }: { spending: Spending }) {
    if (spending.chart) return null;

    return (
        <EmptyChart
            id="spending"
            title="Spending by month"
            line="Add prices and purchase dates to see your spending over time."
        />
    );
}
