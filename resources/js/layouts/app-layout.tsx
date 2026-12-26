import { Form, Head, Link, usePage } from '@inertiajs/react';
import * as React from 'react';

import { RequestProblem } from '@/components/request-problem';
import { StatusMessage } from '@/components/status-message';
import { Button } from '@/components/ui/button';

export function AppLayout({ title, children }: { title: string; children: React.ReactNode }) {
    const { user, admin } = usePage().props.auth;

    return (
        <>
            <Head title={`${title} - Bourbon`} />
            <header className="border-b bg-panel">
                <div className="mx-auto flex max-w-7xl items-center gap-3 px-4 py-2">
                    <Link href="/shelf" className="inline-flex min-h-11 items-center font-display text-lg font-medium">
                        Bourbon
                    </Link>
                    {admin && (
                        <Link href="/admin" data-testid="admin-link" className="inline-flex min-h-11 items-center px-2">
                            Admin
                        </Link>
                    )}
                    <span data-testid="user-name" className="ml-auto min-w-0 truncate text-sm text-muted-foreground">
                        {user?.name}
                    </span>
                    <Form action="/logout" method="post">
                        {({ processing }) => (
                            <Button
                                type="submit"
                                variant="outline"
                                size="touch"
                                disabled={processing}
                                data-testid="logout"
                            >
                                {processing ? 'Logging out…' : 'Log out'}
                            </Button>
                        )}
                    </Form>
                </div>
            </header>
            <main className="mx-auto max-w-7xl p-4">
                <RequestProblem />
                <StatusMessage />
                {children}
            </main>
        </>
    );
}
