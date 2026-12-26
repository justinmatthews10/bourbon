import { Link, usePage } from '@inertiajs/react';

import { AccountForm } from '@/components/account-form';
import { Field } from '@/components/field';
import { PasswordInput } from '@/components/password-input';
import { AppLayout } from '@/layouts/app-layout';

type Proof = 'password' | 'recent_google_login' | 'old_google_login';

function DeleteForm({ askForPassword }: { askForPassword: boolean }) {
    return (
        <AccountForm
            action="/profile/delete"
            method="post"
            submitLabel="Delete my account"
            busyLabel="Deleting…"
            destructive
            data-testid="delete-form"
        >
            {(errors) =>
                askForPassword && (
                    <Field
                        name="password"
                        label="Password"
                        hint="Enter it to show this account is yours. Forgot it? Log out, then choose “Forgot your password?” on the login page."
                        error={errors.password}
                    >
                        {(control) => <PasswordInput {...control} autoComplete="current-password" required />}
                    </Field>
                )
            }
        </AccountForm>
    );
}

function LogInWithGoogleAgain() {
    return (
        <>
            <p data-testid="google-login-too-old" className="mb-4">
                First, show this account is yours. Log out here, then choose Continue with Google. You'll come back to
                this page and have 10 minutes to delete your account.
            </p>
            <AccountForm
                action="/profile/delete/google-login"
                method="post"
                submitLabel="Log out and continue"
                busyLabel="Logging out…"
                data-testid="google-login-again"
            />
        </>
    );
}

export default function ProfileDelete({ proof }: { proof: Proof }) {
    const { user, admin } = usePage().props.auth;

    return (
        <AppLayout title="Delete account">
            <div className="max-w-sm">
                <h1 className="mb-5 text-2xl font-medium">Delete account</h1>
                <p>
                    This deletes the account for{' '}
                    <strong data-testid="delete-email" className="font-medium break-words">
                        {user?.email}
                    </strong>
                    :
                </p>
                <ul className="my-3 list-disc pl-6">
                    <li>your name, email and date of birth</li>
                    <li>how you log in</li>
                    <li>your stash and everything in it</li>
                    {admin && <li>your admin access</li>}
                </ul>
                <p className="mb-6 font-medium">This can't be undone.</p>
                {proof === 'old_google_login' ? (
                    <LogInWithGoogleAgain />
                ) : (
                    <DeleteForm askForPassword={proof === 'password'} />
                )}
                <Link href="/profile" className="mt-4 inline-flex min-h-11 items-center text-primary underline">
                    Keep my account
                </Link>
            </div>
        </AppLayout>
    );
}
