import { EmptyChart } from '@/components/charts/chart-card';
import type { Styles } from '@/types/analytics';

export function StyleMixChart({ styles }: { styles: Styles }) {
    if (styles.chart) return null;

    return <EmptyChart id="style-mix" title="Style mix" line="Add 3 bottles to see your style mix." />;
}
