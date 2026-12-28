import { Head, Link } from '@inertiajs/react';

import { Button } from '@/components/ui/button';
import { usePageTitle } from '@/lib/app-name';

const explanations: Record<number, string> = {
    403: "You don't have access to this page.",
    404: "This page doesn't exist.",
    429: 'Too many tries. Wait a minute and try again.',
    503: 'The app is being updated. Try again in a few minutes.',
};

export default function ErrorPage({ error }: { error: { status: number } }) {
    const explanation = explanations[error.status] ?? 'Something went wrong on our side. Try again in a minute.';

    return (
        <>
            <Head title={usePageTitle('Error')} />
            <main className="flex min-h-svh flex-col items-center justify-center gap-4 p-6 text-center">
                <h1 className="text-xl font-medium">{explanation}</h1>
                <p className="text-sm text-muted-foreground">Error {error.status}</p>
                <Button asChild variant="outline" size="touch">
                    <Link href="/">Go to the start page</Link>
                </Button>
            </main>
        </>
    );
}
