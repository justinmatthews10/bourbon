import { Link } from '@inertiajs/react';

import { AuthForm } from '@/components/auth-form';
import { DateOfBirthField } from '@/components/date-of-birth-field';
import { Field } from '@/components/field';
import { GoogleLogin } from '@/components/google-login';
import { PasswordInput } from '@/components/password-input';
import { Input } from '@/components/ui/input';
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
                        <Field
                            name="password"
                            label="Password"
                            hint="At least 12 characters. A few random words work well."
                            error={errors.password}
                        >
                            {(control) => (
                                <PasswordInput {...control} autoComplete="new-password" minLength={12} required />
                            )}
                        </Field>
                    </>
                )}
            </AuthForm>
            <p className="mt-4 flex flex-wrap items-center justify-center gap-x-2 text-sm">
                Already have an account?
                <Link href="/login" className="inline-flex min-h-11 items-center text-primary underline">
                    Log in
                </Link>
            </p>
        </AuthLayout>
    );
}
