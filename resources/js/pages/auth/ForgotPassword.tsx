import { Link } from '@inertiajs/react';

import { AuthForm } from '@/components/auth-form';
import { Field } from '@/components/field';
import { GoogleLogin } from '@/components/google-login';
import { Input } from '@/components/ui/input';
import { AuthLayout } from '@/layouts/auth-layout';

interface ForgotPasswordProps {
    /** Whether this copy of the app can send emails. */
    can_email: boolean;
    google_login: boolean;
}

function AskForLink() {
    return (
        <>
            <p className="mb-4 text-sm">Enter your email and we'll send you a link to choose a new password.</p>
            <AuthForm action="/forgot-password" submitLabel="Send link" busyLabel="Sending…" remember={false}>
                {(errors) => (
                    <Field name="email" label="Email" error={errors.email}>
                        {(control) => <Input {...control} type="email" autoComplete="email" required />}
                    </Field>
                )}
            </AuthForm>
        </>
    );
}

function WithoutEmail({ google }: { google: boolean }) {
    return (
        <div data-testid="no-reset-email">
            <p className="mb-4 text-sm">
                We can't send emails yet, so there's no link to choose a new password.
                {google && ' If your email is a Gmail address, continue with Google. It opens the same account.'}
            </p>
            <GoogleLogin divider={false} />
        </div>
    );
}

export default function ForgotPassword({ can_email: canEmail, google_login: google }: ForgotPasswordProps) {
    return (
        <AuthLayout title="Reset your password">
            {canEmail ? <AskForLink /> : <WithoutEmail google={google} />}
            <p className="mt-4 flex justify-center text-sm">
                <Link href="/login" className="inline-flex min-h-11 items-center text-primary underline">
                    Back to log in
                </Link>
            </p>
        </AuthLayout>
    );
}
