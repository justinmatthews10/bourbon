import { Link } from '@inertiajs/react';

import { AuthForm } from '@/components/auth-form';
import { Field } from '@/components/field';
import { GoogleLogin } from '@/components/google-login';
import { PasswordInput } from '@/components/password-input';
import { Input } from '@/components/ui/input';
import { AuthLayout } from '@/layouts/auth-layout';

export default function Login() {
    return (
        <AuthLayout title="Log in">
            <GoogleLogin />
            <AuthForm action="/login" submitLabel="Log in" busyLabel="Logging in…">
                {(errors) => (
                    <>
                        <Field name="email" label="Email" error={errors.email}>
                            {(control) => <Input {...control} type="email" autoComplete="email" required />}
                        </Field>
                        <Field name="password" label="Password" error={errors.password}>
                            {(control) => <PasswordInput {...control} autoComplete="current-password" required />}
                        </Field>
                    </>
                )}
            </AuthForm>
            <p className="mt-4 flex justify-center text-sm">
                <Link href="/forgot-password" className="inline-flex min-h-11 items-center text-primary underline">
                    Forgot your password?
                </Link>
            </p>
            <p className="flex flex-wrap items-center justify-center gap-x-2 text-sm">
                New here?
                <Link href="/register" className="inline-flex min-h-11 items-center text-primary underline">
                    Sign up
                </Link>
            </p>
        </AuthLayout>
    );
}
