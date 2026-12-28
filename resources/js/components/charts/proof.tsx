import { EmptyChart } from '@/components/charts/chart-card';
import type { Proof } from '@/types/analytics';

export function ProofChart({ proof }: { proof: Proof }) {
    if (proof.chart) return null;

    return <EmptyChart id="proof" title="Proof of your bottles" line="Add 5 bottles to see your proof spread." />;
}
