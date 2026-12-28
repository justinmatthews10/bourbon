import { Link } from '@inertiajs/react';

import { AppLayout } from '@/layouts/app-layout';

function describeWaiting(count: number) {
    if (count === 0) return 'Nothing to review right now.';

    return count === 1 ? '1 whiskey is waiting for review.' : `${count} whiskeys are waiting for review.`;
}

export default function AdminIndex({ waiting }: { waiting: number }) {
    return (
        <AppLayout title="Admin" tabBarAtEnd>
            <h1 className="text-2xl font-medium">Admin</h1>
            <p data-testid="admin-waiting" className="mt-4">
                {describeWaiting(waiting)}
            </p>
            <Link
                href="/admin/catalog"
                data-testid="review-link"
                className="mt-2 inline-flex min-h-11 items-center text-primary underline"
            >
                Review the catalog
            </Link>
        </AppLayout>
    );
}
