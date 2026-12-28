import { AuthForm } from '@/components/auth-form';
import { DateOfBirthField } from '@/components/date-of-birth-field';
import { AgreeToTerms } from '@/components/legal-links';
import { AuthLayout } from '@/layouts/auth-layout';
import type { User } from '@/types';

export default function GoogleRegister({ account: { name, email } }: { account: User }) {
    return (
        <AuthLayout title="One last step">
            <p className="mb-4 text-sm break-words" data-testid="google-account">
                Signing up as {name === email ? email : `${name} (${email})`}.
            </p>
            <AuthForm action="/register/google" submitLabel="Sign up" busyLabel="Signing up…" remember={false}>
                {(errors) => (
                    <>
                        <input type="hidden" name="shown_email" value={email} />
                        <DateOfBirthField error={errors.date_of_birth} />
                    </>
                )}
            </AuthForm>
            <AgreeToTerms />
            <p className="mt-4 flex flex-wrap items-center justify-center gap-x-2 text-sm">
                Not you?
                <a href="/auth/google/redirect" className="inline-flex min-h-11 items-center text-primary underline">
                    Use another Google account
                </a>
            </p>
        </AuthLayout>
    );
}
