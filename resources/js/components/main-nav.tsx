import { Link, usePage } from '@inertiajs/react';

import { cn } from '@/lib/utils';

const places = [
    {
        href: '/shelf',
        label: 'Stash',
        icon: 'M4 8h16v12H4zM8 8V5h8v3M4 13h16',
    },
    {
        href: '/catalog',
        label: 'Catalog',
        icon: 'M10 3h4v4l2 3v11H8V10l2-3zM8 14h8',
    },
];

export function useCurrent() {
    const path = usePage().url.split('?')[0];

    return (href: string) => {
        if (path === href) return 'page' as const;

        // Adding a missing bourbon and changing a tasting are reached from the catalog.
        if (href === '/catalog' && /^\/(suggestions|tastings)\//.test(path)) return 'true' as const;

        // Changing a bottle is reached from the stash, by way of its bourbon.
        if (href === '/shelf' && path.startsWith('/bottles/')) return 'true' as const;

        return path.startsWith(`${href}/`) ? ('true' as const) : undefined;
    };
}

/** For wide screens. */
export function HeaderNav() {
    const current = useCurrent();

    return (
        <nav aria-label="Main" className="hidden gap-1 lg:flex">
            {places.map(({ href, label }) => (
                <Link
                    key={href}
                    href={href}
                    aria-current={current(href)}
                    className="inline-flex min-h-11 items-center border-b-2 border-transparent px-3 aria-[current]:border-trim aria-[current]:font-medium"
                >
                    {label}
                </Link>
            ))}
        </nav>
    );
}

/** For phones and tablets. It comes after the page's content, so it never hides the end of a page. */
export function TabBar({ floating }: { floating: boolean }) {
    const current = useCurrent();

    return (
        <nav
            aria-label="Main"
            data-testid="tab-bar"
            className={cn(
                'flex border-t-2 bg-panel pb-[env(safe-area-inset-bottom)] lg:hidden',
                floating && 'sticky bottom-0 z-10',
            )}
        >
            {places.map(({ href, label, icon }) => (
                <Link
                    key={href}
                    href={href}
                    aria-current={current(href)}
                    className={cn(
                        'flex min-h-14 flex-1 flex-col items-center justify-center gap-0.5 text-xs text-muted-foreground',
                        'focus-visible:outline-2 focus-visible:-outline-offset-4 focus-visible:outline-ring',
                        'aria-[current]:font-medium aria-[current]:text-gold aria-[current]:underline aria-[current]:underline-offset-4',
                    )}
                >
                    <svg
                        aria-hidden="true"
                        viewBox="0 0 24 24"
                        fill="none"
                        stroke="currentColor"
                        strokeWidth="1.8"
                        strokeLinejoin="round"
                        className="size-6"
                    >
                        <path d={icon} />
                    </svg>
                    {label}
                </Link>
            ))}
        </nav>
    );
}
