import { AuthForm } from '@/components/auth-form';
import { Field } from '@/components/field';
import { PasswordInput } from '@/components/password-input';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { AuthLayout } from '@/layouts/auth-layout';

interface ResetPasswordProps {
    /** Empty when the link is too old, used, replaced or made up. */
    link: { token: string; email: string } | null;
}

export default function ResetPassword({ link }: ResetPasswordProps) {
    if (!link) {
        return (
            <AuthLayout title="This link doesn't work" fullPageLoads>
                <p className="mb-4 text-sm" data-testid="dead-link">
                    Links work once, for 1 hour, and a newer link replaces an older one.
                </p>
                <Button asChild size="touch" className="w-full">
                    <a href="/forgot-password">Get a new link</a>
                </Button>
            </AuthLayout>
        );
    }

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
                        <Field
                            name="password"
                            label="New password"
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
        </AuthLayout>
    );
}
