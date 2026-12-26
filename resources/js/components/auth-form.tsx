import { Form } from '@inertiajs/react';
import * as React from 'react';

import { FocusFirstError } from '@/components/focus-first-error';
import { RememberMe, withRememberFlag } from '@/components/remember-me';
import { RequestProblem } from '@/components/request-problem';
import { Button } from '@/components/ui/button';

interface AuthFormProps {
    action: '/login' | '/register' | '/register/google';
    submitLabel: string;
    busyLabel: string;
    remember?: boolean;
    children: (errors: Record<string, string>) => React.ReactNode;
}

/** An old message may not be the reason if the next submit fails, so it goes as soon as one starts. */
export function ClearOnSubmit({ processing, clearErrors }: { processing: boolean; clearErrors: () => void }) {
    const clear = React.useEffectEvent(clearErrors);

    React.useEffect(() => {
        if (processing) clear();
    }, [processing]);

    return null;
}

export function AuthForm({ action, submitLabel, busyLabel, remember = true, children }: AuthFormProps) {
    const name = action.slice(1).replace('/', '-');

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
