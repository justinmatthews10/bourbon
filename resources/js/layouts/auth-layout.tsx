import { Head, Link, usePage } from '@inertiajs/react';
import * as React from 'react';

export function AuthLayout({ title, children }: { title: string; children: React.ReactNode }) {
    const { status } = usePage().props;

    return (
        <>
            <Head title={`${title} - Bourbon`} />
            <main className="flex min-h-svh flex-col items-center justify-center gap-4 p-4">
                <Link href="/" className="inline-flex min-h-11 items-center px-2 text-lg font-medium">
                    Bourbon
                </Link>
                <div className="w-full max-w-sm rounded-lg border bg-panel p-5 sm:p-8">
                    <h1 className="mb-5 text-2xl font-medium">{title}</h1>
                    {status && (
                        <p role="status" data-testid="status" className="mb-4 rounded-md border p-3 text-sm">
                            {status}
                        </p>
                    )}
                    {children}
                </div>
            </main>
        </>
    );
}
