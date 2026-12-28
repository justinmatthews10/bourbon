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

interface ProfileDeleteProps {
    proof: Proof;
    only_admin: boolean;
}

export default function ProfileDelete({ proof, only_admin: onlyAdmin }: ProfileDeleteProps) {
    const { user, admin } = usePage().props.auth;

    if (onlyAdmin) {
        return (
            <AppLayout title="Delete account" tabBarAtEnd>
                <div className="max-w-sm">
                    <h1 className="mb-5 text-2xl font-medium">Delete account</h1>
                    <p data-testid="only-admin">
                        You're the only admin, so your account can't be deleted yet. Make someone else an admin first.
                    </p>
                    <Link href="/profile" className="mt-4 inline-flex min-h-11 items-center text-primary underline">
                        Back to your profile
                    </Link>
                </div>
            </AppLayout>
        );
    }

    return (
        <AppLayout title="Delete account" tabBarAtEnd>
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
                    <li>your username, friends, friend requests and blocks</li>
                    <li>how you log in</li>
                    <li>your stash and wishlist, with every bottle</li>
                    <li>your ratings and notes</li>
                    <li>your photos</li>
                    {admin && <li>your admin access</li>}
                </ul>
                <p className="mb-3" data-testid="delete-suggestions">
                    Whiskeys you suggested stay, without your name.
                </p>
                <p className="font-medium">This can't be undone.</p>
                <p className="mt-1 mb-6 text-sm text-muted-foreground" data-testid="delete-backups">
                    Our backups keep a copy for about a month. Then it's gone from there too.
                </p>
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
