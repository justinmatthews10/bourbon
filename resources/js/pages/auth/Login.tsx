import { Form, Link } from '@inertiajs/react';

import { Field } from '@/components/field';
import { FocusFirstError } from '@/components/focus-first-error';
import { PasswordInput } from '@/components/password-input';
import { RememberMe, withRememberFlag } from '@/components/remember-me';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { AuthLayout } from '@/layouts/auth-layout';

export default function Login() {
    return (
        <AuthLayout title="Log in">
            <Form
                action="/login"
                method="post"
                noValidate
                transform={withRememberFlag}
                resetOnError={['password']}
                className="grid gap-4"
                data-testid="login-form"
            >
                {({ errors, processing }) => (
                    <>
                        <FocusFirstError errors={errors} />
                        <Field name="email" label="Email" error={errors.email}>
                            {(control) => <Input {...control} type="email" autoComplete="email" required />}
                        </Field>
                        <Field name="password" label="Password" error={errors.password}>
                            {(control) => <PasswordInput {...control} autoComplete="current-password" required />}
                        </Field>
                        <RememberMe />
                        <Button type="submit" className="h-11" disabled={processing} data-testid="login-submit">
                            {processing ? 'Logging in…' : 'Log in'}
                        </Button>
                    </>
                )}
            </Form>
            <p className="mt-4 flex flex-wrap items-center justify-center gap-x-2 text-sm">
                New here?
                <Link href="/register" className="inline-flex min-h-11 items-center text-primary underline">
                    Sign up
                </Link>
            </p>
        </AuthLayout>
    );
}
