import { Link } from '@inertiajs/react';

import { AppLayout } from '@/layouts/app-layout';
import { describeOrigin } from '@/lib/catalog';
import type { Origin } from '@/types/admin';

type Tab = 'waiting' | 'approved' | 'rejected';

const tabs: Record<Tab, { label: string; empty: string }> = {
    waiting: { label: 'Waiting', empty: 'Nothing is waiting. New suggestions show up here.' },
    approved: { label: 'Approved', empty: 'Nothing is approved yet. Approve a waiting one first.' },
    rejected: { label: 'Rejected', empty: 'Nothing is rejected.' },
};

interface Row {
    id: number;
    name: string;
    brand: string;
    origin: Origin;
}

interface CatalogIndexProps {
    tab: Tab;
    entries: { data: Row[]; current_page: number; last_page: number; total: number };
}

const linkStyle = 'inline-flex min-h-11 items-center text-primary underline';

function Pages({ tab, current, last }: { tab: Tab; current: number; last: number }) {
    if (last === 1) return null;

    const address = (page: number) => `/admin/catalog?tab=${tab}&page=${page}`;

    return (
        <nav aria-label="Pages" className="mt-4 flex flex-wrap items-center gap-x-4">
            {current > 1 && (
                <Link href={address(current - 1)} className={linkStyle}>
                    Previous
                </Link>
            )}
            <span>
                Page {current} of {last}
            </span>
            {current < last && (
                <Link href={address(current + 1)} className={linkStyle}>
                    Next
                </Link>
            )}
        </nav>
    );
}

export default function CatalogIndex({ tab, entries }: CatalogIndexProps) {
    return (
        <AppLayout title="Review the catalog" tabBarAtEnd>
            <div className="max-w-2xl">
                <h1 className="text-2xl font-medium">Review the catalog</h1>
                <nav aria-label="Which entries" className="mt-4 flex flex-wrap gap-2 border-b">
                    {Object.entries(tabs).map(([name, { label }]) => (
                        <Link
                            key={name}
                            href={`/admin/catalog?tab=${name}`}
                            aria-current={name === tab ? 'page' : undefined}
                            className="inline-flex min-h-11 items-center border-b-4 border-transparent px-2 aria-[current=page]:border-primary aria-[current=page]:font-medium"
                        >
                            {label}
                        </Link>
                    ))}
                </nav>
                {entries.data.length === 0 ? (
                    <p data-testid="queue-empty" className="mt-4">
                        {tabs[tab].empty}
                    </p>
                ) : (
                    <>
                        <p className="mt-4 text-sm text-muted-foreground">
                            {entries.total} in total{tab === 'waiting' && ', oldest first'}
                        </p>
                        <ul className="mt-2 grid gap-3">
                            {entries.data.map((entry) => (
                                <li key={entry.id} className="min-w-0 rounded-md border bg-panel px-4 py-2">
                                    <Link
                                        href={`/admin/catalog/${entry.id}`}
                                        className="flex min-h-11 items-center font-medium wrap-anywhere underline"
                                    >
                                        {entry.name}
                                    </Link>
                                    <p className="wrap-anywhere">{entry.brand}</p>
                                    <p className="text-sm wrap-anywhere text-muted-foreground">
                                        {describeOrigin(entry.origin)}
                                    </p>
                                </li>
                            ))}
                        </ul>
                    </>
                )}
                <Pages tab={tab} current={entries.current_page} last={entries.last_page} />
            </div>
        </AppLayout>
    );
}
