import { Link } from '@inertiajs/react';

import { AuthForm } from '@/components/auth-form';
import { DateOfBirthField } from '@/components/date-of-birth-field';
import { Field } from '@/components/field';
import { GoogleLogin } from '@/components/google-login';
import { NewPasswordField } from '@/components/new-password-field';
import { Input } from '@/components/ui/input';
import { AgreeToTerms } from '@/components/legal-links';
import { AuthLayout } from '@/layouts/auth-layout';

export default function Register() {
    return (
        <AuthLayout title="Sign up">
            <GoogleLogin />
            <AuthForm action="/register" submitLabel="Sign up" busyLabel="Signing up…">
                {(errors) => (
                    <>
                        <Field name="name" label="Name" error={errors.name}>
                            {(control) => <Input {...control} autoComplete="name" required />}
                        </Field>
                        <Field name="email" label="Email" error={errors.email}>
                            {(control) => <Input {...control} type="email" autoComplete="email" required />}
                        </Field>
                        <DateOfBirthField error={errors.date_of_birth} />
                        <NewPasswordField label="Password" error={errors.password} />
                    </>
                )}
            </AuthForm>
            <AgreeToTerms />
            <p className="mt-4 flex flex-wrap items-center justify-center gap-x-2 text-sm">
                Already have an account?
                <Link href="/login" className="inline-flex min-h-11 items-center text-primary underline">
                    Log in
                </Link>
            </p>
        </AuthLayout>
    );
}
