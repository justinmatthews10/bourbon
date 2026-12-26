import { Form } from '@inertiajs/react';

import {
    AvailabilityField,
    DescriptionField,
    GrainFields,
    NameFields,
    OtherNamesField,
    PriceField,
    StrengthFields,
    StylesField,
} from '@/components/bourbon-fields';
import { ClearOnSubmit } from '@/components/clear-on-submit';
import { FocusFirstError } from '@/components/focus-first-error';
import { ReleaseFields } from '@/components/release-fields';
import { Button } from '@/components/ui/button';
import type { Entry } from '@/types/admin';

/** Every field of a catalog entry. Approving saves them too. */
export function ReviewForm({ entry }: { entry: Entry }) {
    const approved = entry.status === 'approved';

    return (
        // noValidate: the server writes the messages, shown next to each field.
        // A new version starts the form afresh, so the fields and the version sent with them always belong together.
        <Form
            key={entry.version}
            action={`/admin/catalog/${entry.id}`}
            method="put"
            noValidate
            className="grid gap-5"
            data-testid="review-form"
        >
            {({ errors, processing, clearErrors }) => {
                const part = { values: entry, errors };

                return (
                    <>
                        <ClearOnSubmit processing={processing} clearErrors={clearErrors} />
                        <FocusFirstError errors={errors} />
                        <input type="hidden" name="shown_version" value={entry.version} />
                        <NameFields {...part} />
                        <StylesField {...part} />
                        <StrengthFields {...part} />
                        <GrainFields {...part} />
                        <PriceField {...part} />
                        <AvailabilityField
                            name="availability"
                            value={entry.availability}
                            empty="Not chosen yet"
                            hint="Everyone sees this as its rarity. The price has nothing to do with it."
                            error={errors.availability}
                        />
                        <DescriptionField {...part} />
                        <OtherNamesField {...part} />
                        <ReleaseFields releases={entry.releases} errors={errors} clearErrors={clearErrors} />
                        <div className="flex flex-wrap gap-3">
                            {/* First, so pressing Enter in a field saves and never approves. */}
                            <Button
                                type="submit"
                                size="touch"
                                variant={approved ? 'default' : 'outline'}
                                disabled={processing}
                                data-testid="save"
                            >
                                {processing ? 'Saving…' : 'Save'}
                            </Button>
                            {!approved && (
                                <Button
                                    type="submit"
                                    name="approve"
                                    value="true"
                                    size="touch"
                                    disabled={processing}
                                    data-testid="approve"
                                >
                                    Save and approve
                                </Button>
                            )}
                        </div>
                    </>
                );
            }}
        </Form>
    );
}
