import { Form, usePage } from '@inertiajs/react';
import * as React from 'react';

import { ClearOnSubmit } from '@/components/clear-on-submit';
import { FocusFirstError } from '@/components/focus-first-error';
import { Button } from '@/components/ui/button';

interface AccountFormProps {
    action: string;
    method: 'post' | 'put' | 'delete';
    submitLabel: string;
    busyLabel: string;
    destructive?: boolean;
    children?: (errors: Record<string, string>) => React.ReactNode;
    'data-testid': string;
}

/** For pages inside AppLayout, which already says why a submit got no answer. */
export function AccountForm({
    action,
    method,
    submitLabel,
    busyLabel,
    destructive = false,
    children,
    'data-testid': testId,
}: AccountFormProps) {
    const { user } = usePage().props.auth;

    return (
        // noValidate: the server writes the messages, shown next to each field.
        // A new account starts the form afresh, so nothing typed for the last one can be sent.
        <Form
            key={user?.email}
            action={action}
            method={method}
            noValidate
            resetOnError={['password']}
            className="grid gap-4"
            data-testid={testId}
        >
            {({ errors, processing, clearErrors }) => (
                <>
                    <ClearOnSubmit processing={processing} clearErrors={clearErrors} />
                    <FocusFirstError errors={errors} />
                    {/* Another tab can switch accounts, so the server checks this is still the one shown. */}
                    <input type="hidden" name="shown_email" value={user?.email} />
                    {children?.(errors)}
                    <Button
                        type="submit"
                        size="touch"
                        variant={destructive ? 'destructive' : 'default'}
                        disabled={processing}
                        data-testid={`${testId}-submit`}
                    >
                        {processing ? busyLabel : submitLabel}
                    </Button>
                </>
            )}
        </Form>
    );
}
