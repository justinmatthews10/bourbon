import { useEffect, useRef } from 'react';

import { AuthForm } from '@/components/auth-form';
import { Field } from '@/components/field';
import { NewPasswordField } from '@/components/new-password-field';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { AuthLayout } from '@/layouts/auth-layout';

interface ResetPasswordProps {
    /** Empty when the link is too old, used, replaced or made up. */
    link: { token: string; email: string } | null;
}

/** It takes focus so screen readers read it out, also when the link stops working on submit. */
function DeadLink() {
    const message = useRef<HTMLParagraphElement>(null);

    useEffect(() => message.current?.focus(), []);

    return (
        <AuthLayout title="This link doesn't work" fullPageLoads>
            <p ref={message} tabIndex={-1} className="mb-4 text-sm outline-none" data-testid="dead-link">
                No password was changed. Links work once, for 1 hour, and a newer link replaces an older one.
            </p>
            <Button asChild size="touch" className="w-full">
                <a href="/forgot-password">Get a new link</a>
            </Button>
        </AuthLayout>
    );
}

export default function ResetPassword({ link }: ResetPasswordProps) {
    if (!link) return <DeadLink />;

    return (
        <AuthLayout title="Choose a new password" fullPageLoads>
            <AuthForm
                name="reset-password"
                action={`/reset-password/${link.token}?email=${encodeURIComponent(link.email)}`}
                submitLabel="Change password"
                busyLabel="Changing…"
                remember={false}
            >
                {(errors) => (
                    <>
                        {/* Tells password managers which account the new password is for. */}
                        <Field name="email" label="Email">
                            {(control) => (
                                <Input {...control} type="email" value={link.email} autoComplete="username" readOnly />
                            )}
                        </Field>
                        <NewPasswordField label="New password" error={errors.password} />
                    </>
                )}
            </AuthForm>
        </AuthLayout>
    );
}
