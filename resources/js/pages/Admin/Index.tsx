import { AppLayout } from '@/layouts/app-layout';

export default function AdminIndex() {
    return (
        <AppLayout title="Admin">
            <h1 className="text-2xl font-medium">Admin</h1>
            <p data-testid="admin-empty" className="mt-4">
                Nothing to review yet.
            </p>
        </AppLayout>
    );
}
