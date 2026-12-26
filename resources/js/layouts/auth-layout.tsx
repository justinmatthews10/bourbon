import { Head, Link, usePage } from '@inertiajs/react';
import * as React from 'react';

interface AuthLayoutProps {
    title: string;
    /** For pages with their own referrer rule, which the next page would otherwise keep. */
    fullPageLoads?: boolean;
    children: React.ReactNode;
}

export function AuthLayout({ title, fullPageLoads = false, children }: AuthLayoutProps) {
    const { status } = usePage().props;
    const HomeLink = fullPageLoads ? 'a' : Link;

    return (
        <>
            <Head title={`${title} - Bourbon`} />
            <main className="flex min-h-svh flex-col items-center justify-center gap-4 p-4">
                <HomeLink href="/" className="inline-flex min-h-11 items-center px-2 text-lg font-medium">
                    Bourbon
                </HomeLink>
                <div className="w-full max-w-sm rounded-lg border bg-panel p-5 sm:p-8">
                    <h1 className="mb-5 text-2xl font-medium">{title}</h1>
                    {/* Stays mounted so screen readers notice the message arriving. */}
                    <div role="status">
                        {status && (
                            <p data-testid="status" className="mb-4 rounded-md border p-3 text-sm">
                                {status}
                            </p>
                        )}
                    </div>
                    {children}
                </div>
            </main>
        </>
    );
}
