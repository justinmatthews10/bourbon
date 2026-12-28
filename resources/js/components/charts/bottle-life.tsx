import { EmptyChart } from '@/components/charts/chart-card';
import type { BottleLife } from '@/types/analytics';

export function BottleLifeChart({ bottleLife }: { bottleLife: BottleLife }) {
    if (bottleLife.chart) return null;

    return (
        <EmptyChart
            id="bottle-life"
            title="How long an open bottle lasts"
            line="Finish 3 bottles to see how long yours last."
        />
    );
}
