import { Head, Link } from '@inertiajs/react';
import * as React from 'react';

import { StatusMessage } from '@/components/status-message';

export function AuthLayout({ title, children }: { title: string; children: React.ReactNode }) {
    return (
        <>
            <Head title={`${title} - Bourbon`} />
            <main className="flex min-h-svh flex-col items-center justify-center gap-4 p-4">
                <Link href="/" className="inline-flex min-h-11 items-center px-2 text-lg font-medium">
                    Bourbon
                </Link>
                <div className="w-full max-w-sm rounded-lg border bg-panel p-5 sm:p-8">
                    <h1 className="mb-5 text-2xl font-medium">{title}</h1>
                    <StatusMessage />
                    {children}
                </div>
            </main>
        </>
    );
}
