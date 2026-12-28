import { Link } from '@inertiajs/react';
import type { ComponentProps, ReactNode } from 'react';

import { ChangeButton } from '@/components/add-friend';
import { ConfirmDialog } from '@/components/confirm-dialog';
import { Button } from '@/components/ui/button';
import type { BlockedPerson, ListedFriend } from '@/types/friends';

interface AskFirstProps {
    /** On the button that asks, and on the one that does it. */
    label: string;
    /** Whom it's about, in the question and for a screen reader. */
    name: string;
    change: Pick<ComponentProps<typeof ChangeButton>, 'address' | 'method' | 'data'>;
    /** What's lost. */
    children: ReactNode;
}

/** A button that asks before it ends something with someone. */
function AskFirst({ label, name, change, children }: AskFirstProps) {
    return (
        <ConfirmDialog
            label={label}
            name={`${label} ${name}`}
            title={`${label} ${name}?`}
            answers={({ cancel, onSending }) => (
                <div className="flex flex-wrap gap-3">
                    <Button type="button" variant="outline" size="touch" onClick={cancel}>
                        Cancel
                    </Button>
                    <ChangeButton {...change} onSending={onSending} variant="destructive" data-testid="confirm">
                        {label}
                    </ChangeButton>
                </div>
            )}
        >
            {children}
        </ConfirmDialog>
    );
}

interface BlockButtonProps {
    id: number;
    name: string;
    /** What came with them, so it counts even if they ended it since. */
    shown: string;
    isFriend?: boolean;
}

/** For a friend, or someone who asked. */
export function BlockButton({ id, name, shown, isFriend = false }: BlockButtonProps) {
    return (
        <AskFirst
            label="Block"
            name={name}
            change={{ method: 'post', address: '/friends/blocks', data: { person: id, shown } }}
        >
            {isFriend
                ? "You're no longer friends then: neither of you sees the other's stash, wishlist or news."
                : 'Their request goes away.'}{' '}
            They can't find you or ask you. They aren't told. You can unblock them on this page.
        </AskFirst>
    );
}

function FriendRow({ friend: { id, name, username, shown } }: { friend: ListedFriend }) {
    return (
        <li
            data-testid="friend"
            className="flex flex-wrap items-center justify-between gap-x-4 gap-y-2 border-t py-3 first:border-t-0 last:pb-0"
        >
            <span className="grid min-w-0">
                <Link
                    href={`/friends/${id}`}
                    className="inline-flex min-h-11 items-center font-medium wrap-anywhere underline"
                >
                    {name}
                </Link>
                {username && <span className="text-sm wrap-anywhere text-muted-foreground">{username}</span>}
            </span>
            <span className="flex flex-wrap gap-2">
                <AskFirst label="Remove" name={name} change={{ method: 'delete', address: `/friends/${id}` }}>
                    Neither of you sees the other's stash, wishlist or news anymore. They aren't told. Either of you can
                    ask again.
                </AskFirst>
                <BlockButton id={id} name={name} shown={shown} isFriend />
            </span>
        </li>
    );
}

function BlockedRow({ blocked: { id, username } }: { blocked: BlockedPerson }) {
    const name = username ?? 'Someone without a username';

    return (
        <li
            data-testid="blocked-person"
            className="flex flex-wrap items-center justify-between gap-x-4 gap-y-2 border-t py-3 first:border-t-0 last:pb-0"
        >
            <span className="min-w-0 wrap-anywhere">{name}</span>
            <ChangeButton
                method="delete"
                address={`/friends/blocks/${id}`}
                variant="outline"
                aria-label={`Unblock ${name}`}
            >
                Unblock
            </ChangeButton>
        </li>
    );
}

/** The friends, and whoever is blocked (story 8.3). */
export function FriendList({ friends, blocked }: { friends: ListedFriend[]; blocked: BlockedPerson[] }) {
    return (
        <>
            {friends.length > 0 && (
                <section
                    id="your-friends"
                    data-testid="friend-list"
                    className="scroll-mt-4 rounded-lg border-2 bg-panel p-4"
                >
                    <h2 className="text-lg font-medium">Your friends</h2>
                    <ul>
                        {friends.map((friend) => (
                            <FriendRow key={friend.id} friend={friend} />
                        ))}
                    </ul>
                </section>
            )}
            {blocked.length > 0 && (
                <section data-testid="blocked" className="rounded-lg border-2 bg-panel p-4">
                    <h2 className="text-lg font-medium">Blocked</h2>
                    <p className="mt-1">They can't find you or ask you. Unblocking doesn't make you friends again.</p>
                    <ul>
                        {blocked.map((person) => (
                            <BlockedRow key={person.id} blocked={person} />
                        ))}
                    </ul>
                </section>
            )}
        </>
    );
}
