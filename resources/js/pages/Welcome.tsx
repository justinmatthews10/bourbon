import { Head } from '@inertiajs/react';

import { Button } from '@/components/ui/button';

export default function Welcome() {
    return (
        <>
            <Head title="Bourbon" />
            <main className="flex min-h-svh items-center justify-center p-6">
                <section
                    data-testid="welcome"
                    className="w-full max-w-md rounded-lg border-2 border-trim bg-panel p-8 text-center shadow-sm"
                >
                    <h1 className="font-display text-3xl font-medium tracking-wide">Bourbon</h1>
                    <p className="mt-3 text-muted-foreground">Your shelf, in your pocket. Coming soon.</p>
                    <Button className="mt-6" disabled>
                        Open my stash
                    </Button>
                </section>
            </main>
        </>
    );
}
