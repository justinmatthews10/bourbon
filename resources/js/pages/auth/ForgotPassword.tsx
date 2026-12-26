import { Link } from '@inertiajs/react';

import { AuthForm } from '@/components/auth-form';
import { Field } from '@/components/field';
import { Input } from '@/components/ui/input';
import { AuthLayout } from '@/layouts/auth-layout';

export default function ForgotPassword() {
    return (
        <AuthLayout title="Reset your password">
            <p className="mb-4 text-sm">Enter your email and we'll send you a link to choose a new password.</p>
            <AuthForm action="/forgot-password" submitLabel="Send link" busyLabel="Sending…" remember={false}>
                {(errors) => (
                    <Field name="email" label="Email" error={errors.email}>
                        {(control) => <Input {...control} type="email" autoComplete="email" required />}
                    </Field>
                )}
            </AuthForm>
            <p className="mt-4 flex justify-center text-sm">
                <Link href="/login" className="inline-flex min-h-11 items-center text-primary underline">
                    Back to log in
                </Link>
            </p>
        </AuthLayout>
    );
}
