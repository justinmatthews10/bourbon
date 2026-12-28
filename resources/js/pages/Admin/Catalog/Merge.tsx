import { Form, Link } from '@inertiajs/react';

import { Field } from '@/components/field';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { AppLayout } from '@/layouts/app-layout';
import { describeStrength } from '@/lib/review';
import type { Summary } from '@/types/admin';

interface CatalogMergeProps {
    entry: Summary;
    /** Empty shows the likely duplicates. */
    q: string;
    found: Summary[];
    most_results: number;
}

const linkStyle = 'inline-flex min-h-11 items-center text-primary underline';

export default function CatalogMerge({ entry, q, found, most_results: mostResults }: CatalogMergeProps) {
    return (
        <AppLayout title={`Merge ${entry.name}`} tabBarAtEnd>
            <div className="max-w-2xl">
                <Link href={`/admin/catalog/${entry.id}`} className={`${linkStyle} wrap-anywhere`}>
                    Back to {entry.name}
                </Link>
                <h1 className="text-2xl font-medium wrap-anywhere">Merge {entry.name}</h1>
                <p className="mt-2 mb-6">
                    Choose the approved whiskey to keep. You'll see both before anything happens.
                </p>
                <Form
                    // Keeps the search box, and the keyboard focus in it.
                    options={{ preserveState: true }}
                    action={`/admin/catalog/${entry.id}/merge`}
                    method="get"
                    className="flex flex-wrap items-end gap-3"
                >
                    <div className="min-w-0 flex-1">
                        <Field name="q" label="Search approved whiskeys">
                            {(control) => <Input {...control} type="search" maxLength={100} defaultValue={q} />}
                        </Field>
                    </div>
                    <Button type="submit" size="touch" variant="outline">
                        Search
                    </Button>
                </Form>
                <h2 className="mt-6 text-lg font-medium">{q ? 'Found' : 'Likely the same'}</h2>
                {found.length === 0 && (
                    <p data-testid="merge-empty" className="mt-2 wrap-anywhere">
                        {q ? `No approved whiskey matches “${q}”.` : 'None. Search for the one to keep.'}
                    </p>
                )}
                <ul className="mt-2 grid gap-3">
                    {found.map((bourbon) => (
                        <li key={bourbon.id} className="min-w-0 rounded-md border bg-panel px-4 py-2 wrap-anywhere">
                            <Link href={`/admin/catalog/${entry.id}/merge/${bourbon.id}`} className={linkStyle}>
                                {bourbon.name}
                            </Link>
                            <p className="text-sm">
                                {bourbon.brand}, {describeStrength(bourbon)}
                            </p>
                        </li>
                    ))}
                </ul>
                {found.length === mostResults && (
                    <p className="mt-4 text-sm">Only the first {mostResults} are shown. Type more of the name.</p>
                )}
            </div>
        </AppLayout>
    );
}
