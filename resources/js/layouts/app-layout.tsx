import { Form, Head, Link, usePage } from '@inertiajs/react';
import * as React from 'react';

import { HeaderNav, TabBar, useCurrent } from '@/components/main-nav';
import { RequestProblem } from '@/components/request-problem';
import { StatusMessage } from '@/components/status-message';
import { Button } from '@/components/ui/button';

/** Stands in for the name on phones, where there's no room for it. */
function PersonIcon() {
    return (
        <svg
            aria-hidden="true"
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            strokeWidth="2"
            strokeLinecap="round"
            className="size-6 sm:hidden"
        >
            <circle cx="12" cy="8" r="4" />
            <path d="M4 21a8 8 0 0 1 16 0" />
        </svg>
    );
}

export function AppLayout({
    title,
    tabBarAtEnd = false,
    children,
}: {
    title: string;
    /** For pages with a form, and admin pages: the tab bar then never floats over a field, button or link. */
    tabBarAtEnd?: boolean;
    children: React.ReactNode;
}) {
    const { user, admin } = usePage().props.auth;
    const current = useCurrent();

    return (
        // A new person starts the page afresh, so what the last one typed is never shown to them or sent as theirs.
        <div key={user?.id} className="flex min-h-svh flex-col">
            <Head title={`${title} - Bourbon`} />
            <header className="border-b bg-panel">
                <div className="mx-auto flex max-w-7xl items-center gap-1 px-4 py-2 sm:gap-3">
                    <Link href="/shelf" className="inline-flex min-h-11 items-center font-display text-lg font-medium">
                        Bourbon
                    </Link>
                    <HeaderNav />
                    {admin && (
                        <Link
                            href="/admin"
                            aria-current={current('/admin')}
                            data-testid="admin-link"
                            className="inline-flex min-h-11 items-center border-b-2 border-transparent px-2 aria-[current]:border-trim aria-[current]:font-medium"
                        >
                            Admin
                        </Link>
                    )}
                    <Link
                        href="/profile"
                        aria-label={`${user?.name}, your profile`}
                        data-testid="user-name"
                        className="ml-auto inline-flex min-h-11 min-w-11 items-center justify-center text-sm text-muted-foreground underline"
                    >
                        <PersonIcon />
                        <span className="hidden truncate sm:inline">{user?.name}</span>
                    </Link>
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
            <main className="mx-auto w-full max-w-7xl flex-1 p-4">
                <RequestProblem />
                <StatusMessage />
                {children}
            </main>
            <TabBar floating={!tabBarAtEnd} />
        </div>
    );
}
