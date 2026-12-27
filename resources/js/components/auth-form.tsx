import { Form } from '@inertiajs/react';
import * as React from 'react';

import { ClearOnSubmit } from '@/components/clear-on-submit';
import { FocusFirstError } from '@/components/focus-first-error';
import { RememberMe, withRememberFlag } from '@/components/remember-me';
import { RequestProblem } from '@/components/request-problem';
import { Button } from '@/components/ui/button';

interface AuthFormProps {
    action: '/login' | '/register' | '/register/google' | '/forgot-password' | `/reset-password/${string}`;
    /** For test ids. Set it when the action holds a secret. */
    name?: string;
    submitLabel: string;
    busyLabel: string;
    remember?: boolean;
    children: (errors: Record<string, string>) => React.ReactNode;
}

export function AuthForm({
    action,
    name = action.slice(1).replace('/', '-'),
    submitLabel,
    busyLabel,
    remember = true,
    children,
}: AuthFormProps) {
    return (
        // noValidate: the server writes the messages, shown next to each field.
        <Form
            action={action}
            method="post"
            noValidate
            transform={remember ? withRememberFlag : undefined}
            resetOnError={['password']}
            className="grid gap-4"
            data-testid={`${name}-form`}
        >
            {({ errors, processing, clearErrors }) => (
                <>
                    <ClearOnSubmit processing={processing} clearErrors={clearErrors} />
                    <FocusFirstError errors={errors} />
                    <RequestProblem />
                    {children(errors)}
                    {remember && <RememberMe />}
                    <Button type="submit" size="touch" disabled={processing} data-testid={`${name}-submit`}>
                        {processing ? busyLabel : submitLabel}
                    </Button>
                </>
            )}
        </Form>
    );
}
