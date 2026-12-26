import { Link } from '@inertiajs/react';

import { ProposedEntry, type Json } from '@/components/proposed-entry';
import { RejectForm } from '@/components/reject-form';
import { ReviewForm } from '@/components/review-form';
import { AppLayout } from '@/layouts/app-layout';
import { describeOrigin, describeStrength } from '@/lib/catalog';
import type { Entry, Origin, Status, Summary } from '@/types/admin';

const statuses: Record<Status, string> = {
    draft: 'Waiting for review',
    approved: 'Approved: everyone can see it',
    rejected: 'Rejected',
};

const linkStyle = 'inline-flex min-h-11 items-center text-primary underline';

function Duplicates({ entry, duplicates }: { entry: Entry; duplicates: Summary[] }) {
    if (duplicates.length === 0) return null;

    return (
        <section data-testid="duplicates" className="mb-6 rounded-md border bg-panel p-4">
            <h2 className="font-medium">This might be in the catalog already</h2>
            <ul className="mt-2 grid gap-3">
                {duplicates.map((duplicate) => (
                    <li key={duplicate.id} className="wrap-anywhere">
                        <Link href={`/admin/catalog/${duplicate.id}`} className={linkStyle}>
                            {duplicate.name}
                        </Link>
                        <p className="text-sm">
                            {duplicate.brand}, {describeStrength(duplicate)}. {statuses[duplicate.status]}.
                        </p>
                        {duplicate.status === 'approved' && (
                            <Link href={`/admin/catalog/${entry.id}/merge/${duplicate.id}`} className={linkStyle}>
                                Merge into this one
                            </Link>
                        )}
                    </li>
                ))}
            </ul>
        </section>
    );
}

interface Source {
    text: string;
    is_link: boolean;
}

function Sources({ sources }: { sources: Source[] }) {
    if (sources.length === 0) return <p>No sources were given.</p>;

    return (
        <ul data-testid="sources">
            {sources.map(({ text, is_link: isLink }, index) => (
                <li key={index} className="wrap-anywhere">
                    {isLink ? (
                        <a href={text} target="_blank" rel="noreferrer noopener" className={linkStyle}>
                            {text}
                        </a>
                    ) : (
                        text
                    )}
                </li>
            ))}
        </ul>
    );
}

interface CatalogShowProps {
    entry: Entry;
    origin: Origin;
    proposed: Record<string, Json> | null;
    sources: Source[];
    rejection_reason: string | null;
    duplicates: Summary[];
}

export default function CatalogShow({
    entry,
    origin,
    proposed,
    sources,
    rejection_reason: reason,
    duplicates,
}: CatalogShowProps) {
    return (
        <AppLayout title={entry.name} tabBarAtEnd>
            <div className="max-w-2xl">
                <Link href="/admin/catalog" className={linkStyle}>
                    Back to the list
                </Link>
                <h1 className="text-2xl font-medium wrap-anywhere">{entry.name}</h1>
                <p data-testid="entry-status" className="mt-1">
                    {statuses[entry.status]}
                </p>
                <p className="mb-6 text-sm wrap-anywhere text-muted-foreground">{describeOrigin(origin)}</p>
                <Duplicates entry={entry} duplicates={duplicates} />
                {proposed && (
                    <section className="mb-6">
                        <h2 className="text-lg font-medium">What was sent</h2>
                        <details>
                            <summary className="flex min-h-11 cursor-pointer items-center text-primary underline">
                                Show it as it was before any edits
                            </summary>
                            <ProposedEntry proposed={proposed} />
                        </details>
                        <h3 className="mt-2 text-sm font-medium">Sources</h3>
                        <Sources sources={sources} />
                    </section>
                )}
                <h2 className="mb-4 text-lg font-medium">The bourbon</h2>
                <ReviewForm entry={entry} />
                <section className="mt-10 border-t pt-6">
                    <h2 className="text-lg font-medium">Something else</h2>
                    <p className="mb-4 text-sm text-muted-foreground">
                        Changed anything above? Save it first, or it's lost.
                    </p>
                    <Link href={`/admin/catalog/${entry.id}/merge`} data-testid="merge-link" className={linkStyle}>
                        Merge it into another bourbon
                    </Link>
                    {entry.status !== 'approved' && (
                        <div className="mt-4">
                            <RejectForm entry={entry} origin={origin} reason={reason} />
                        </div>
                    )}
                </section>
            </div>
        </AppLayout>
    );
}
