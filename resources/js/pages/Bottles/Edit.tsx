import { Form, Link } from '@inertiajs/react';

import { AskBeforeLeaving } from '@/components/ask-before-leaving';
import { BottleFields } from '@/components/bottle-fields';
import { BottlePhotoControl } from '@/components/bottle-photo-control';
import { ClearOnSubmit } from '@/components/clear-on-submit';
import { ConfirmRemove } from '@/components/confirm-remove';
import { Field } from '@/components/field';
import { FocusFirstError } from '@/components/focus-first-error';
import { StopperPicker } from '@/components/stopper-picker';
import { TodayField } from '@/components/today-field';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { WholeFormError } from '@/components/whole-form-error';
import { AppLayout } from '@/layouts/app-layout';
import { useFilledFrom } from '@/lib/filled-from';
import { statusNames } from '@/lib/shelf';
import type { StopperLetter } from '@/lib/stoppers';
import type { Release } from '@/types';
import type { BottleDetails } from '@/types/shelf';

interface EditProps {
    product: { id: number; name: string };
    releases: Release[];
    /** Letters of the person's other bottles. `null` when this whiskey's stopper has none. */
    stoppers: StopperLetter[] | null;
    /** Without an `own_value`, the store price counts. */
    bottle: BottleDetails & { release_id: number | null; own_value: string | null; version: string };
}

export default function BottlesEdit({ product, releases, stoppers, bottle }: EditProps) {
    const { status } = bottle;
    const version = useFilledFrom(bottle.version);

    return (
        <AppLayout title="Change this bottle">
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
                <Form
                    action={`/bottles/${bottle.id}`}
                    method="put"
                    noValidate
                    options={{ preserveScroll: true }}
                    className="grid gap-5"
                    data-testid="bottle-form"
                >
                    {({ errors, processing, clearErrors }) => (
                        <>
                            <AskBeforeLeaving />
                            <ClearOnSubmit processing={processing} clearErrors={clearErrors} />
                            <FocusFirstError errors={errors} />
                            <WholeFormError errors={errors} />
                            <input type="hidden" name="shown_version" value={version} />
                            {stoppers && (
                                <StopperPicker
                                    has={stoppers}
                                    chosen={bottle.stopper_letter}
                                    error={errors.stopper_letter}
                                />
                            )}
                            <BottleFields releases={releases} errors={errors} values={bottle} />
                            <Field
                                name="own_value"
                                label="Your own value (optional), in dollars"
                                hint="Your stats count it instead of the store price. Only you can see it."
                                error={errors.own_value}
                            >
                                {(control) => (
                                    <Input
                                        {...control}
                                        inputMode="decimal"
                                        autoComplete="off"
                                        defaultValue={bottle.own_value ?? ''}
                                    />
                                )}
                            </Field>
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
                <BottlePhotoControl bottle={bottle} />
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
                        Its price, your own value, store{bottle.photo ? ', dates and photo' : ' and dates'} are deleted.
                        This can't be undone.
                    </ConfirmRemove>
                </section>
            </div>
        </AppLayout>
    );
}
