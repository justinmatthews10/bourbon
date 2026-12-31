import type { FormDataConvertible } from '@inertiajs/core';
import { Form, Link, usePage } from '@inertiajs/react';
import { useRef, useState, type ReactNode } from 'react';

import { AskBeforeLeaving } from '@/components/ask-before-leaving';
import { ClearOnSubmit } from '@/components/clear-on-submit';
import { Field } from '@/components/field';
import { FocusFirstError } from '@/components/focus-first-error';
import { Icon } from '@/components/icon';
import { Button } from '@/components/ui/button';
import { Checkbox } from '@/components/ui/checkbox';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import type { FriendSettings } from '@/types/friends';

type FormValues = Record<string, FormDataConvertible>;

const panel = 'rounded-lg border bg-panel p-4';

function Switch({ name, on, label, children }: { name: string; on: boolean; label: string; children: ReactNode }) {
    return (
        <div className="relative flex gap-3 border-t py-3">
            <div className="min-w-0 flex-1">
                {/* Covers the row, so a tap anywhere on it counts. */}
                <Label htmlFor={name} className="text-base leading-6 after:absolute after:inset-0">
                    {label}
                </Label>
                <p id={`${name}-hint`} className="text-sm text-muted-foreground">
                    {children}
                </p>
            </div>
            <Checkbox
                id={name}
                name={name}
                defaultChecked={on}
                aria-describedby={`${name}-hint`}
                className="relative m-1 size-6"
            />
        </div>
    );
}

function Switches({ settings }: { settings: FriendSettings }) {
    return (
        <div>
            <Switch name="shares_stash" on={settings.shares_stash} label="Your stash">
                What you own or tasted, with your stars, flavors and stats.
            </Switch>
            <Switch name="shares_wishlist" on={settings.shares_wishlist} label="Your wishlist">
                Whiskeys you're looking for.
            </Switch>
            <Switch name="shares_notes" on={settings.shares_notes} label="Your written notes">
                What you wrote with your ratings, also earlier ones. Only while they see your stash.
            </Switch>
        </div>
    );
}

const switches = ['shares_stash', 'shares_wishlist', 'shares_notes'] as const;

/** A checkbox submits "on" or nothing; the server expects a boolean, and only for what they changed here. */
const changedSwitches = (data: FormValues, settings: FriendSettings) =>
    Object.fromEntries(
        switches.map((name) => [name, data[name] === 'on'] as const).filter(([name, on]) => on !== settings[name]),
    );

/** What the server gets of the username: nothing if it wasn't changed on this form. */
const changedUsername = (data: FormValues, settings: FriendSettings): FormValues =>
    data.username === (settings.username ?? '') ? { keep_username: true } : { username: data.username };

interface SettingsFormProps {
    settings: FriendSettings;
    transform: (data: FormValues) => FormValues;
    onSaved?: () => void;
    /** Beside Save. */
    also?: ReactNode;
    'data-testid': string;
    children: (errors: Partial<Record<string, string>>) => ReactNode;
}

function SettingsForm({ settings, transform, onSaved, also, 'data-testid': testId, children }: SettingsFormProps) {
    const { user } = usePage().props.auth;

    return (
        // noValidate: the server writes the messages. Once saved, or for someone else, it starts afresh.
        <Form
            key={JSON.stringify([user?.id, settings])}
            action="/friends/settings"
            method="put"
            noValidate
            options={{ preserveScroll: 'errors' }}
            transform={transform}
            onSuccess={onSaved}
            className="grid gap-4"
            data-testid={testId}
        >
            {({ errors, processing, clearErrors }) => (
                <>
                    <ClearOnSubmit processing={processing} clearErrors={clearErrors} />
                    <FocusFirstError errors={errors} />
                    {children(errors)}
                    <div className="flex flex-wrap gap-3">
                        {also}
                        <Button
                            type="submit"
                            size="touch"
                            disabled={processing}
                            data-testid={`${testId}-submit`}
                            className="flex-1"
                        >
                            {processing ? 'Saving…' : 'Save'}
                        </Button>
                    </div>
                </>
            )}
        </Form>
    );
}

function UsernameField({ username, error, autoFocus }: { username: string; error?: string; autoFocus?: boolean }) {
    return (
        <Field
            name="username"
            label="Username"
            hint={`3 to 20 letters, numbers or underscores (_).${username && ' Empty it to remove it.'}`}
            error={error}
        >
            {(control) => (
                // Off, or a password manager fills in the email they log in with.
                <Input
                    {...control}
                    defaultValue={username}
                    autoFocus={autoFocus}
                    autoComplete="off"
                    autoCapitalize="none"
                    autoCorrect="off"
                    spellCheck={false}
                />
            )}
        </Field>
    );
}

/** For someone without a username: picks one, together with the three switches (story 8.1). */
export function FriendSettingsForm({ settings }: { settings: FriendSettings }) {
    return (
        <section aria-labelledby="friend-settings" className={panel}>
            <h2 id="friend-settings" className="text-lg font-medium">
                Pick a username
            </h2>
            <p className="mt-1 mb-4 text-sm text-muted-foreground">
                Friends find you by it. Until you pick one, nobody can find you or ask to be your friend.
            </p>
            <SettingsForm
                settings={settings}
                transform={(data) => ({ ...changedUsername(data, settings), ...changedSwitches(data, settings) })}
                data-testid="friend-settings"
            >
                {(errors) => (
                    <>
                        <UsernameField username="" error={errors.username} />
                        <fieldset>
                            <legend className="mb-2 text-sm font-medium">What your friends see</legend>
                            <Switches settings={settings} />
                        </fieldset>
                        <p className="text-sm text-muted-foreground">
                            Friends, and anyone you ask to be one, always see your name. Nobody sees prices, your own
                            values for bottles, stores, when you bought, opened or finished a bottle, finished bottles,
                            photos or your email.
                        </p>
                    </>
                )}
            </SettingsForm>
        </section>
    );
}

export function PreviewLink() {
    return (
        <Button asChild variant="outline" size="touch" className="w-full">
            <Link href="/friends/preview">
                <Icon name="eye" className="size-4.5" />
                See your page as a friend
            </Link>
        </Button>
    );
}

/** The three switches, saved together (story 8.9). */
export function SharingSwitches({ settings }: { settings: FriendSettings }) {
    return (
        <section aria-labelledby="sharing" className={panel}>
            <h2 id="sharing" className="mb-3 text-lg font-medium">
                Your friends can see
            </h2>
            <SettingsForm
                settings={settings}
                transform={(data) => ({ keep_username: true, ...changedSwitches(data, settings) })}
                data-testid="friend-settings"
            >
                {() => (
                    <>
                        <AskBeforeLeaving question="Leave without saving? Your friends still see what they saw before." />
                        <Switches settings={settings} />
                    </>
                )}
            </SettingsForm>
            <div className="mt-3">
                <PreviewLink />
            </div>
        </section>
    );
}

/** The username, and a form to change it that opens when asked for (story 8.9). */
export function YourUsername({ settings }: { settings: FriendSettings & { username: string } }) {
    const { username } = settings;
    const [changing, setChanging] = useState(false);
    const change = useRef<HTMLButtonElement>(null);

    return (
        <section aria-labelledby="your-username" data-testid="your-username" className={panel}>
            <div className="flex items-center gap-3">
                <div className="min-w-0 flex-1">
                    <h2 id="your-username" className="text-lg font-medium">
                        Your username
                    </h2>
                    <p className="text-sm wrap-anywhere text-muted-foreground">@{username}</p>
                </div>
                <Button
                    ref={change}
                    type="button"
                    variant="outline"
                    size="touch"
                    aria-expanded={changing}
                    aria-label="Change your username"
                    onClick={() => setChanging(!changing)}
                >
                    Change
                </Button>
            </div>
            {changing && (
                <div className="mt-4 border-t pt-4">
                    <p className="mb-4 text-sm text-muted-foreground">
                        If you change it, links you shared stop working, and someone else can take the old one. Your
                        friends stay your friends.
                    </p>
                    <SettingsForm
                        settings={settings}
                        transform={(data) => changedUsername(data, settings)}
                        onSaved={() => setChanging(false)}
                        also={
                            <Button
                                type="button"
                                variant="outline"
                                size="touch"
                                className="flex-1"
                                onClick={() => {
                                    setChanging(false);
                                    change.current?.focus();
                                }}
                            >
                                Cancel
                            </Button>
                        }
                        data-testid="username-form"
                    >
                        {(errors) => <UsernameField username={username} error={errors.username} autoFocus />}
                    </SettingsForm>
                </div>
            )}
        </section>
    );
}
