import { Form, Head, Link, usePage } from '@inertiajs/react';
import * as React from 'react';

import { PlaceIcon, sidebarLink, SidebarNav, TabBar, useCurrent } from '@/components/main-nav';
import { RequestProblem } from '@/components/request-problem';
import { StatusMessage } from '@/components/status-message';
import { Button } from '@/components/ui/button';
import { useAppName, usePageTitle } from '@/lib/app-name';
import { cn } from '@/lib/utils';

/** On phones it stands in for the name, because there's no room for that. */
function PersonIcon() {
    return (
        <svg
            aria-hidden="true"
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            strokeWidth="2"
            strokeLinecap="round"
            className="size-6 shrink-0 sm:hidden lg:block"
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
        <div
            key={user?.id}
            className="flex min-h-svh flex-col lg:grid lg:grid-cols-[13rem_minmax(0,1fr)] lg:grid-rows-[1fr]"
        >
            <Head title={usePageTitle(title)} />
            {/* A bar on top of small screens, a sidebar on wide ones. */}
            <header className="border-b bg-panel lg:sticky lg:top-0 lg:h-svh lg:overflow-y-auto lg:border-r-2 lg:border-b-0">
                <div className="flex items-center gap-1 px-4 py-2 sm:gap-3 lg:min-h-full lg:flex-col lg:items-stretch lg:gap-0 lg:px-0 lg:py-4">
                    <Link
                        href="/shelf"
                        className="inline-flex min-h-11 items-center font-display leading-tight font-medium min-[375px]:whitespace-nowrap sm:text-lg lg:mb-3 lg:px-5 lg:text-xl lg:focus-visible:outline-2 lg:focus-visible:-outline-offset-2 lg:focus-visible:outline-ring"
                    >
                        {useAppName()}
                    </Link>
                    <SidebarNav />
                    {admin && (
                        <Link
                            href="/admin"
                            aria-current={current('/admin')}
                            data-testid="admin-link"
                            className={cn(
                                'inline-flex min-h-11 items-center border-b-2 border-transparent px-2 aria-[current]:border-trim aria-[current]:font-medium',
                                sidebarLink,
                            )}
                        >
                            <PlaceIcon
                                icon="M12 3l7 3v5c0 5-3 8-7 10-4-2-7-5-7-10V6zM9 12l2 2 4-4"
                                className="max-lg:hidden"
                            />
                            Admin
                        </Link>
                    )}
                    <Link
                        href="/profile"
                        aria-label={`${user?.name}, your profile`}
                        aria-current={current('/profile')}
                        data-testid="user-name"
                        className={cn(
                            'ml-auto inline-flex min-h-11 min-w-11 items-center justify-center text-sm text-muted-foreground underline',
                            sidebarLink,
                            'lg:mt-auto lg:ml-0 lg:text-foreground lg:no-underline',
                        )}
                    >
                        <PersonIcon />
                        <span className="hidden truncate sm:inline">{user?.name}</span>
                    </Link>
                    <Form action="/logout" method="post" className="lg:mt-2 lg:px-4">
                        {({ processing }) => (
                            <Button
                                type="submit"
                                variant="outline"
                                size="touch"
                                disabled={processing}
                                data-testid="logout"
                                className="lg:w-full"
                            >
                                {processing ? 'Logging out…' : 'Log out'}
                            </Button>
                        )}
                    </Form>
                </div>
            </header>
            <main className="mx-auto w-full max-w-[67rem] min-w-0 flex-1 p-4 lg:py-6">
                <RequestProblem />
                <StatusMessage />
                {children}
            </main>
            <TabBar floating={!tabBarAtEnd} />
        </div>
    );
}
