import { Form, Link } from '@inertiajs/react';

import { BottleFields } from '@/components/bottle-fields';
import { ClearOnSubmit } from '@/components/clear-on-submit';
import { ConfirmRemove } from '@/components/confirm-remove';
import { FocusFirstError } from '@/components/focus-first-error';
import { TodayField } from '@/components/today-field';
import { Button } from '@/components/ui/button';
import { AppLayout } from '@/layouts/app-layout';
import { statusNames } from '@/lib/shelf';
import type { Release } from '@/types';
import type { BottleStatus } from '@/types/shelf';

interface EditProps {
    product: { id: number; name: string };
    releases: Release[];
    bottle: {
        id: number;
        version: string;
        status: BottleStatus;
        release_id: number | null;
        price: string | null;
        store: string | null;
        purchase_date: string | null;
        size_ml: number;
        opened_on: string | null;
        finished_on: string | null;
    };
}

export default function BottlesEdit({ product, releases, bottle }: EditProps) {
    const { status, version } = bottle;

    return (
        <AppLayout title="Change this bottle" tabBarAtEnd>
            <div className="mx-auto max-w-[480px]">
                <Link
                    href={`/catalog/${product.id}`}
                    className="inline-flex min-h-11 max-w-full items-center text-primary underline"
                >
                    <span className="min-w-0 wrap-anywhere">Back to {product.name}</span>
                </Link>
                <h1 className="text-2xl font-medium">Change this bottle</h1>
                <p className="mt-2 mb-6 wrap-anywhere text-muted-foreground">
                    {product.name}. This bottle is {statusNames[status].toLowerCase()}.
                </p>
                {/* noValidate: the server writes the messages, shown next to each field. */}
                {/* A new version starts the form afresh, so the fields and the version sent with them belong together. */}
                <Form
                    key={version}
                    action={`/bottles/${bottle.id}`}
                    method="put"
                    noValidate
                    options={{ preserveScroll: true }}
                    className="grid gap-5"
                    data-testid="bottle-form"
                >
                    {({ errors, processing, clearErrors }) => (
                        <>
                            <ClearOnSubmit processing={processing} clearErrors={clearErrors} />
                            <FocusFirstError errors={errors} />
                            <input type="hidden" name="shown_version" value={version} />
                            <BottleFields releases={releases} errors={errors} values={bottle} />
                            {status !== 'sealed' && (
                                <TodayField
                                    name="opened_on"
                                    label="Day you opened it"
                                    hint={status === 'finished' ? 'Leave it empty if it was never opened.' : undefined}
                                    error={errors.opened_on}
                                    defaultValue={bottle.opened_on ?? ''}
                                />
                            )}
                            {status === 'finished' && (
                                <TodayField
                                    name="finished_on"
                                    label="Day you finished it"
                                    error={errors.finished_on}
                                    defaultValue={bottle.finished_on ?? ''}
                                />
                            )}
                            <Button type="submit" size="touch" disabled={processing} data-testid="bottle-submit">
                                {processing ? 'Saving…' : 'Save'}
                            </Button>
                        </>
                    )}
                </Form>
                <section className="mt-8 border-t pt-6">
                    <h2 className="font-medium">Added by mistake?</h2>
                    <p className="mt-1 mb-3 text-sm text-muted-foreground">
                        {status === 'finished'
                            ? 'Remove it only if you never had it.'
                            : 'If you finished it or gave it away, mark it as finished instead. That keeps it in your history.'}
                    </p>
                    <ConfirmRemove
                        action={`/bottles/${bottle.id}`}
                        shown={{ shown_version: version }}
                        label="Remove this bottle"
                        title="Remove this bottle?"
                        data-testid="remove-bottle"
                    >
                        Its price, store and dates are deleted. This can't be undone.
                    </ConfirmRemove>
                </section>
            </div>
        </AppLayout>
    );
}
