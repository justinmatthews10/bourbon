import { AppLayout } from '@/layouts/app-layout';

export default function ShelfIndex() {
    return (
        <AppLayout title="Your stash">
            <h1 className="font-display text-2xl font-medium tracking-wide">Your stash</h1>
            <section
                data-testid="shelf-empty"
                className="mt-4 rounded-lg border-2 border-trim bg-panel p-8 text-center"
            >
                <h2 className="text-lg font-medium">Your stash is empty.</h2>
                <p className="mt-2">Add the first bottle you own.</p>
                <p className="mt-2 text-muted-foreground">Adding bottles is coming soon.</p>
            </section>
        </AppLayout>
    );
}
