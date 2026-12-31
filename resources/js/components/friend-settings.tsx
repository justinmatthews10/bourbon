import { Form, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

import { ClearOnSubmit } from '@/components/clear-on-submit';
import { Field } from '@/components/field';
import { FocusFirstError } from '@/components/focus-first-error';
import { Button } from '@/components/ui/button';
import { Checkbox } from '@/components/ui/checkbox';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import type { FriendSettings } from '@/types/friends';

function Switch({ name, on, label, children }: { name: string; on: boolean; label: string; children: ReactNode }) {
    return (
        <div className="flex gap-3">
            <Checkbox id={name} name={name} defaultChecked={on} aria-describedby={`${name}-hint`} className="mt-3" />
            <div className="min-w-0 flex-1">
                <Label htmlFor={name} className="flex min-h-11 items-center">
                    {label}
                </Label>
                <p id={`${name}-hint`} className="text-sm text-muted-foreground">
                    {children}
                </p>
            </div>
        </div>
    );
}

const switches = ['shares_stash', 'shares_wishlist', 'shares_notes'] as const;

/** A checkbox submits "on" or nothing; the server expects a boolean, and only for what they changed here. */
const changedSwitches = (data: Record<string, unknown>, settings: FriendSettings) =>
    Object.fromEntries(
        switches.map((name) => [name, data[name] === 'on'] as const).filter(([name, on]) => on !== settings[name]),
    );

/** The username and the three switches (story 8.1). */
export function FriendSettingsForm({ settings }: { settings: FriendSettings }) {
    const { user } = usePage().props.auth;
    const { username } = settings;

    return (
        <section aria-labelledby="friend-settings" className="rounded-lg border bg-panel p-4">
            <h2 id="friend-settings" className="text-lg font-medium">
                {username === null ? 'Pick a username' : 'Username and what friends see'}
            </h2>
            <p className="mt-1 mb-4 text-sm text-muted-foreground">
                {username === null
                    ? 'Friends find you by it. Until you pick one, nobody can find you or ask to be your friend.'
                    : 'Friends find you by your username. If you change it, links you shared stop working, and someone else can take the old one. Your friends stay your friends.'}
            </p>
            {/* noValidate: the server writes the messages. Once saved, or for someone else, it starts afresh. */}
            <Form
                key={JSON.stringify([user?.id, settings])}
                action="/friends/settings"
                method="put"
                noValidate
                options={{ preserveScroll: 'errors' }}
                transform={(data) => ({
                    ...(data.username === (username ?? '') ? { keep_username: true } : { username: data.username }),
                    ...changedSwitches(data, settings),
                })}
                className="grid max-w-sm gap-4"
                data-testid="friend-settings"
            >
                {({ errors, processing, clearErrors }) => (
                    <>
                        <ClearOnSubmit processing={processing} clearErrors={clearErrors} />
                        <FocusFirstError errors={errors} />
                        <Field
                            name="username"
                            label="Username"
                            hint={`3 to 20 letters, numbers or underscores (_).${username === null ? '' : ' Empty it to remove it.'}`}
                            error={errors.username}
                        >
                            {(control) => (
                                // Off, or a password manager fills in the email they log in with.
                                <Input
                                    {...control}
                                    defaultValue={username ?? ''}
                                    autoComplete="off"
                                    autoCapitalize="none"
                                    autoCorrect="off"
                                    spellCheck={false}
                                />
                            )}
                        </Field>
                        <fieldset className="grid gap-2">
                            <legend className="text-sm font-medium">What your friends see</legend>
                            <Switch name="shares_stash" on={settings.shares_stash} label="Your stash">
                                Whiskeys you own or tasted, with your stars and flavors.
                            </Switch>
                            <Switch name="shares_wishlist" on={settings.shares_wishlist} label="Your wishlist">
                                Whiskeys you're looking for.
                            </Switch>
                            <Switch name="shares_notes" on={settings.shares_notes} label="Your written notes">
                                What you wrote with your ratings, also earlier ones. Only while they see your stash.
                            </Switch>
                        </fieldset>
                        <p className="text-sm text-muted-foreground">
                            Friends, and anyone you ask to be one, always see your name. Nobody sees prices, your own
                            values for bottles, stores, when you bought, opened or finished a bottle, finished bottles,
                            photos or your email.
                        </p>
                        <Button type="submit" size="touch" disabled={processing} data-testid="friend-settings-submit">
                            {processing ? 'Saving…' : 'Save'}
                        </Button>
                    </>
                )}
            </Form>
        </section>
    );
}
