import { Form } from '@inertiajs/react';

import { ClearOnSubmit } from '@/components/clear-on-submit';
import { Field } from '@/components/field';
import { FocusFirstError } from '@/components/focus-first-error';
import { Button } from '@/components/ui/button';
import { Textarea } from '@/components/ui/textarea';
import type { Entry, Origin } from '@/types/admin';

interface RejectFormProps {
    entry: Entry;
    origin: Origin;
    reason: string | null;
}

export function RejectForm({ entry, origin, reason }: RejectFormProps) {
    const rejected = entry.status === 'rejected';
    const hint =
        origin.kind === 'person'
            ? `Optional. ${origin.name} sees this next to the suggestion, so write it for them.`
            : 'Optional. Only admins see this, because nobody is waiting for an answer.';

    // Without a record of who sent it, there's nowhere to keep a reason.
    if (rejected && origin.kind === 'unknown') return null;

    return (
        <Form
            key={entry.version}
            action={`/admin/catalog/${entry.id}/rejection`}
            method="post"
            noValidate
            className="grid gap-4"
            data-testid="reject-form"
        >
            {({ errors, processing, clearErrors }) => (
                <>
                    <ClearOnSubmit processing={processing} clearErrors={clearErrors} />
                    <FocusFirstError errors={errors} />
                    <input type="hidden" name="shown_version" value={entry.version} />
                    {origin.kind !== 'unknown' && (
                        <Field name="reason" label="Reason for rejecting it" hint={hint} error={errors.reason}>
                            {(control) => <Textarea {...control} rows={3} defaultValue={reason ?? ''} />}
                        </Field>
                    )}
                    <Button
                        type="submit"
                        size="touch"
                        variant="outline"
                        className="justify-self-start"
                        disabled={processing}
                        data-testid="reject"
                    >
                        {rejected ? 'Save the reason' : 'Reject'}
                    </Button>
                </>
            )}
        </Form>
    );
}
