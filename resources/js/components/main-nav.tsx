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
    {
        href: '/recommendations',
        label: 'For you',
        icon: 'M12 3l2.5 6.5L21 12l-6.5 2.5L12 21l-2.5-6.5L3 12l6.5-2.5z',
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

export function PlaceIcon({ icon, className }: { icon: string; className?: string }) {
    return (
        <svg
            aria-hidden="true"
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            strokeWidth="1.8"
            strokeLinejoin="round"
            className={cn('size-6 shrink-0', className)}
        >
            <path d={icon} />
        </svg>
    );
}

/** One line in the sidebar of a wide screen, with a bar beside the current one. */
export const sidebarLink =
    'lg:min-h-12 lg:justify-start lg:gap-3 lg:border-b-0 lg:border-l-4 lg:border-transparent lg:px-4 lg:hover:bg-slot lg:focus-visible:outline-2 lg:focus-visible:-outline-offset-2 lg:focus-visible:outline-ring lg:aria-[current]:border-trim lg:aria-[current]:text-gold';

/** In the sidebar of a wide screen. */
export function SidebarNav() {
    const current = useCurrent();

    return (
        <nav aria-label="Main" className="hidden lg:grid">
            {places.map(({ href, label, icon }) => (
                <Link
                    key={href}
                    href={href}
                    aria-current={current(href)}
                    className={cn('flex items-center aria-[current]:font-medium', sidebarLink)}
                >
                    <PlaceIcon icon={icon} />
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
                    <PlaceIcon icon={icon} />
                    {label}
                </Link>
            ))}
        </nav>
    );
}
