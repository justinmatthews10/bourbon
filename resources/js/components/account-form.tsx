import { Form } from '@inertiajs/react';
import * as React from 'react';

import { ClearOnSubmit } from '@/components/auth-form';
import { FocusFirstError } from '@/components/focus-first-error';
import { Button } from '@/components/ui/button';

interface AccountFormProps {
    action: string;
    method: 'post' | 'put';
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
    return (
        // noValidate: the server writes the messages, shown next to each field.
        <Form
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
