import { Head, Link } from '@inertiajs/react';
import * as React from 'react';

import { StatusMessage } from '@/components/status-message';
import { useAppName, usePageTitle } from '@/lib/app-name';

interface AuthLayoutProps {
    title: string;
    /** For pages with their own referrer rule, which the next page would otherwise keep. */
    fullPageLoads?: boolean;
    children: React.ReactNode;
}

export function AuthLayout({ title, fullPageLoads = false, children }: AuthLayoutProps) {
    const HomeLink = fullPageLoads ? 'a' : Link;

    return (
        <>
            <Head title={usePageTitle(title)} />
            <main className="flex min-h-svh flex-col items-center justify-center gap-4 p-4">
                <HomeLink href="/" className="inline-flex min-h-11 items-center px-2 text-lg font-medium">
                    {useAppName()}
                </HomeLink>
                <div className="w-full max-w-sm rounded-lg border bg-panel p-5 sm:p-8">
                    <h1 className="mb-5 text-2xl font-medium">{title}</h1>
                    <StatusMessage />
                    {children}
                </div>
            </main>
        </>
    );
}
