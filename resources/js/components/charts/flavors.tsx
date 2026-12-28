import { EmptyChart } from '@/components/charts/chart-card';
import type { Flavors } from '@/types/analytics';

export function FlavorsChart({ flavors }: { flavors: Flavors }) {
    if (flavors.chart) return null;

    return (
        <EmptyChart
            id="flavors"
            title="What I love tastes like"
            line="Rate 3 bourbons 4 stars or more and add flavor tags to see what you love."
        />
    );
}
