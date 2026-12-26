import { Form, Link } from '@inertiajs/react';

import { Field } from '@/components/field';
import { FocusFirstError } from '@/components/focus-first-error';
import { PasswordInput } from '@/components/password-input';
import { RememberMe, withRememberFlag } from '@/components/remember-me';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { AuthLayout } from '@/layouts/auth-layout';

export default function Register() {
    return (
        <AuthLayout title="Sign up">
            {/* noValidate: the server writes the messages, shown next to each field. */}
            <Form
                action="/register"
                method="post"
                noValidate
                transform={withRememberFlag}
                resetOnError={['password']}
                className="grid gap-4"
                data-testid="register-form"
            >
                {({ errors, processing }) => (
                    <>
                        <FocusFirstError errors={errors} />
                        <Field name="name" label="Name" error={errors.name}>
                            {(control) => <Input {...control} autoComplete="name" required />}
                        </Field>
                        <Field name="email" label="Email" error={errors.email}>
                            {(control) => <Input {...control} type="email" autoComplete="email" required />}
                        </Field>
                        <Field
                            name="date_of_birth"
                            label="Date of birth"
                            hint="You must be 21 or older."
                            error={errors.date_of_birth}
                        >
                            {(control) => <Input {...control} type="date" autoComplete="bday" required />}
                        </Field>
                        <Field
                            name="password"
                            label="Password"
                            hint="At least 12 characters. A few random words works well."
                            error={errors.password}
                        >
                            {(control) => (
                                <PasswordInput {...control} autoComplete="new-password" minLength={12} required />
                            )}
                        </Field>
                        <RememberMe />
                        <Button type="submit" className="h-11" disabled={processing} data-testid="register-submit">
                            {processing ? 'Signing up…' : 'Sign up'}
                        </Button>
                    </>
                )}
            </Form>
            <p className="mt-4 flex flex-wrap items-center justify-center gap-x-2 text-sm">
                Already have an account?
                <Link href="/login" className="inline-flex min-h-11 items-center text-primary underline">
                    Log in
                </Link>
            </p>
        </AuthLayout>
    );
}
