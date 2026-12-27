import { Link } from '@inertiajs/react';

import { Button } from '@/components/ui/button';
import { AppLayout } from '@/layouts/app-layout';

export default function RecommendationsIndex() {
    return (
        <AppLayout title="Recommendations: coming soon">
            <div className="mx-auto max-w-[720px]">
                <h1 className="font-display text-2xl font-medium wrap-anywhere">Recommendations: coming soon</h1>
                <div className="mt-4 rounded-lg border-2 bg-panel p-4">
                    <p>
                        Later, this page will suggest bourbons from the catalog that you may like, and say why. It will
                        go by your own ratings, notes and stash.
                    </p>
                    <p className="mt-3">It isn't ready yet. The ratings you add now will help it when it is.</p>
                    <Button asChild size="touch" className="mt-4">
                        <Link href="/catalog">Browse the catalog</Link>
                    </Button>
                </div>
            </div>
        </AppLayout>
    );
}
