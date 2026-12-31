import { Form, Link, usePage } from '@inertiajs/react';

import { AccountForm } from '@/components/account-form';
import { Field } from '@/components/field';
import { LegalLinks } from '@/components/legal-links';
import { ThemeSwitch } from '@/components/theme-switch';
import { Button } from '@/components/ui/button';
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

const files = [
    { file: 'bourbon.json', label: 'Everything, in one file', kind: 'JSON' },
    { file: 'stash.csv', label: 'Stash and wishlist', kind: 'CSV' },
    { file: 'bottles.csv', label: 'Bottles', kind: 'CSV' },
    { file: 'ratings.csv', label: 'Ratings and notes', kind: 'CSV' },
];

function Downloads() {
    return (
        <section aria-labelledby="downloads" className="mt-10">
            <h2 id="downloads" className="text-lg font-medium">
                Download your data
            </h2>
            <p className="mt-1 text-sm text-muted-foreground">
                CSV files open in a spreadsheet. The JSON file is for other apps. Left out: your name, username, email,
                date of birth and photos, your friends, requests and blocks, what you let friends see, and whiskeys you
                only suggested. The{' '}
                <Link href="/privacy" className="text-primary underline">
                    privacy page
                </Link>{' '}
                says what friends can see and what we keep.
            </p>
            <ul className="mt-2">
                {files.map(({ file, label, kind }) => (
                    <li key={file}>
                        {/* A plain link, not a `download` one: that would save whatever comes back, such as an error page. */}
                        <a
                            href={`/profile/export/${file}`}
                            data-testid={`download-${file}`}
                            className="inline-flex min-h-11 items-center text-primary underline"
                        >
                            {label} ({kind})
                        </a>
                    </li>
                ))}
            </ul>
        </section>
    );
}

function LogOut() {
    return (
        <Form action="/logout" method="post">
            {({ processing }) => (
                <Button type="submit" variant="outline" size="touch" disabled={processing} data-testid="logout">
                    {processing ? 'Logging out…' : 'Log out'}
                </Button>
            )}
        </Form>
    );
}

function PhoneLogins({ count }: { count: number }) {
    return (
        <section aria-labelledby="phones" className="mt-10" data-testid="phone-logins">
            <h2 id="phones" className="text-lg font-medium">
                Phone app
            </h2>
            <p className="mt-1 mb-3">You're logged in on {count === 1 ? '1 phone' : `${count} phones`}.</p>
            <AccountForm
                action="/profile/phone-logins"
                method="delete"
                submitLabel={count === 1 ? 'Log out that phone' : 'Log out all phones'}
                busyLabel="Logging out…"
                data-testid="phone-logins-form"
            />
        </section>
    );
}

interface ProfileShowProps {
    logs_in_with: LoginMethods;
    phone_logins: number;
}

export default function ProfileShow({ logs_in_with: loginMethods, phone_logins: phoneLogins }: ProfileShowProps) {
    const { user } = usePage().props.auth;

    return (
        <AppLayout title="Your profile">
            <div className="max-w-sm">
                <div className="mb-5 flex flex-wrap items-center justify-between gap-2">
                    <h1 className="text-2xl font-medium">Your profile</h1>
                    <LogOut />
                </div>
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
                <ThemeSwitch />
                <section aria-labelledby="friends" className="mt-10">
                    <h2 id="friends" className="text-lg font-medium">
                        Friends
                    </h2>
                    <p className="mt-1 text-sm text-muted-foreground">
                        Your username, what friends can see of yours, and who you blocked.
                    </p>
                    <Link
                        href="/friends/sharing"
                        data-testid="what-friends-see"
                        className="inline-flex min-h-11 items-center text-primary underline"
                    >
                        What friends see
                    </Link>
                </section>
                <Downloads />
                {phoneLogins > 0 && <PhoneLogins count={phoneLogins} />}
                <Link
                    href="/profile/delete"
                    data-testid="profile-delete"
                    className="mt-8 inline-flex min-h-11 items-center text-destructive underline"
                >
                    Delete account
                </Link>
                <LegalLinks className="mt-6 justify-start border-t pt-2" />
            </div>
        </AppLayout>
    );
}
