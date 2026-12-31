import { ChangeButton } from '@/components/add-friend';
import { BackHeading } from '@/components/back-heading';
import { FriendSettingsForm, PreviewLink, SharingSwitches, YourUsername } from '@/components/friend-settings';
import { PersonRow, personName } from '@/components/person-row';
import { AppLayout } from '@/layouts/app-layout';
import type { BlockedPerson, SharingProps } from '@/types/friends';

function NeverShown() {
    return (
        <section aria-labelledby="never-shown" data-testid="never-shown" className="rounded-lg border bg-panel p-4">
            <h2 id="never-shown" className="text-lg font-medium">
                Never shown
            </h2>
            <p className="mt-1.5">
                Prices, your own values for bottles, stores, when you bought, opened or finished a bottle, finished
                bottles, photos, your email and your date of birth.
            </p>
            <p className="mt-1.5 text-sm text-muted-foreground">
                Friends, and anyone you ask to be one, always see your name.
            </p>
        </section>
    );
}

function Blocked({ people }: { people: BlockedPerson[] }) {
    return (
        <section aria-labelledby="blocked" data-testid="blocked" className="rounded-lg border bg-panel p-4">
            <h2 id="blocked" className="text-lg font-medium">
                Blocked
            </h2>
            <p className="mt-1 mb-3 text-sm text-muted-foreground">
                They can't find you or ask you. Unblocking doesn't make you friends again.
            </p>
            <ul>
                {people.map(({ id, username }) => (
                    <PersonRow key={id} username={username} data-testid="blocked-person">
                        <ChangeButton
                            method="delete"
                            address={`/friends/blocks/${id}`}
                            variant="outline"
                            aria-label={`Unblock ${personName(username)}`}
                        >
                            Unblock
                        </ChangeButton>
                    </PersonRow>
                ))}
            </ul>
        </section>
    );
}

/** Everything about what friends see, and who can't find the person (story 8.9). */
export default function FriendsSharing({ settings, blocked }: SharingProps) {
    const { username } = settings;

    return (
        <AppLayout title="What friends see">
            <div className="mx-auto grid max-w-[720px] gap-4">
                <BackHeading title="What friends see" />
                {username === null ? (
                    <>
                        <FriendSettingsForm settings={settings} />
                        <PreviewLink />
                    </>
                ) : (
                    <>
                        <SharingSwitches settings={settings} />
                        <NeverShown />
                        <YourUsername settings={{ ...settings, username }} />
                    </>
                )}
                {blocked.length > 0 && <Blocked people={blocked} />}
            </div>
        </AppLayout>
    );
}
