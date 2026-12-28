import { Link, usePage } from '@inertiajs/react';

import { PersonActions } from '@/components/add-friend';
import { FriendSettingsForm } from '@/components/friend-settings';
import { AppLayout } from '@/layouts/app-layout';
import type { AddProps, FoundPerson, FriendSettings, Standing } from '@/types/friends';

const EXPLAINED: Record<Standing, string> = {
    none: 'You both see more of each other only after they accept.',
    requested: "You're friends once they accept.",
    asked_me: 'They asked you.',
    friends: "You're friends.",
};

function Person({ person, settings }: { person: FoundPerson; settings: FriendSettings }) {
    const { username, standing } = person;
    // They have to see who asks. Saying yes to them takes no username.
    const needsUsername = standing === 'none' && settings.username === null;

    return (
        <>
            {/* Not in the display font: that has no small letters. */}
            <h1 className="text-2xl font-medium wrap-anywhere">{standing === 'none' ? `Add ${username}` : username}</h1>
            {needsUsername ? (
                <>
                    <p>Pick a username first, so {username} can see who asks.</p>
                    <FriendSettingsForm settings={settings} />
                </>
            ) : (
                <section
                    data-testid="person"
                    className="flex flex-wrap items-center justify-between gap-3 rounded-lg border-2 bg-panel p-4"
                >
                    <p>{EXPLAINED[standing]}</p>
                    <PersonActions person={person} />
                </section>
            )}
        </>
    );
}

function Nobody({ own }: { own: boolean }) {
    return (
        <>
            <h1 className="font-display text-2xl font-medium">Add a friend</h1>
            <p data-testid="nobody" className="rounded-lg border-2 bg-panel p-4">
                {own ? 'This is your own link. Send it to someone you want to add.' : 'Nobody here has that username.'}
            </p>
        </>
    );
}

/** Where a share link goes (story 8.2). */
export default function FriendsAdd({ person, settings }: AddProps) {
    const asked = usePage().url.split('?')[0]!.split('/').pop()!;
    const own = settings.username !== null && asked.toLowerCase() === settings.username.toLowerCase();

    return (
        <AppLayout title="Add a friend" tabBarAtEnd>
            <div className="mx-auto grid max-w-[720px] gap-4">
                {person ? <Person person={person} settings={settings} /> : <Nobody own={own} />}
                <p>
                    <Link href="/friends" className="inline-flex min-h-11 items-center underline">
                        Go to Friends
                    </Link>
                </p>
            </div>
        </AppLayout>
    );
}
