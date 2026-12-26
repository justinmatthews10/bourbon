import { Link, usePage } from '@inertiajs/react';

import { AccountForm } from '@/components/account-form';
import { Field } from '@/components/field';
import { Input } from '@/components/ui/input';
import { AppLayout } from '@/layouts/app-layout';

interface LoginMethods {
    password: boolean;
    google: boolean;
}

function describeLogins({ password, google }: LoginMethods) {
    if (password && google) return 'Email and password, or Google';

    return google ? 'Google' : 'Email and password';
}

export default function ProfileShow({ logs_in_with: loginMethods }: { logs_in_with: LoginMethods }) {
    const { user } = usePage().props.auth;

    return (
        <AppLayout title="Your profile" tabBarAtEnd>
            <div className="max-w-sm">
                <h1 className="mb-5 text-2xl font-medium">Your profile</h1>
                <AccountForm
                    action="/profile"
                    method="put"
                    submitLabel="Save name"
                    busyLabel="Saving…"
                    data-testid="profile-form"
                >
                    {(errors) => (
                        <Field name="name" label="Name" error={errors.name}>
                            {(control) => <Input {...control} defaultValue={user?.name} autoComplete="name" required />}
                        </Field>
                    )}
                </AccountForm>
                <dl className="mt-8 grid gap-4">
                    <div>
                        <dt className="text-sm font-medium">Email</dt>
                        <dd data-testid="profile-email" className="mt-1 break-words">
                            {user?.email}
                        </dd>
                    </div>
                    <div>
                        <dt className="text-sm font-medium">How you log in</dt>
                        <dd data-testid="profile-logins" className="mt-1">
                            {describeLogins(loginMethods)}
                        </dd>
                    </div>
                </dl>
                <Link
                    href="/profile/delete"
                    data-testid="profile-delete"
                    className="mt-8 inline-flex min-h-11 items-center text-destructive underline"
                >
                    Delete account
                </Link>
            </div>
        </AppLayout>
    );
}
