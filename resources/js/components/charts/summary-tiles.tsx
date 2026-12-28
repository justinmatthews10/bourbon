import { Link } from '@inertiajs/react';

import { EmptyChart } from '@/components/charts/chart-card';
import { Button } from '@/components/ui/button';
import type { Summary } from '@/types/analytics';

export function SummaryTiles({ summary }: { summary: Summary | null }) {
    if (summary) return null;

    return (
        <EmptyChart id="summary" title="Your collection" line="Add a bottle to see your collection summary.">
            <Button asChild size="touch" className="self-start">
                <Link href="/catalog">Browse the catalog</Link>
            </Button>
        </EmptyChart>
    );
}
