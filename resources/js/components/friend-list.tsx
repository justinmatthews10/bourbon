import { Link } from '@inertiajs/react';
import { useEffect, useId, useRef, useState, type ComponentProps, type ReactNode } from 'react';

import { ChangeButton } from '@/components/add-friend';
import { RequestProblem } from '@/components/request-problem';
import { Button } from '@/components/ui/button';
import type { BlockedPerson, Friend } from '@/types/friends';

interface AskFirstProps {
    /** On the button that asks, and on the one that does it. */
    label: string;
    /** Whom it's about, in the question and for a screen reader. */
    name: string;
    change: Pick<ComponentProps<typeof ChangeButton>, 'address' | 'method' | 'data'>;
    /** What's lost. */
    children: ReactNode;
}

/** A button that asks before it ends something with someone. The page that comes back no longer has them, or this. */
function AskFirst({ label, name, change, children }: AskFirstProps) {
    const id = useId();
    const [open, setOpen] = useState(false);
    const dialog = useRef<HTMLDialogElement>(null);
    const opener = useRef<HTMLButtonElement>(null);

    // The browser's own dialog: it keeps focus inside and closes on Esc.
    useEffect(() => {
        if (open) dialog.current?.showModal();
    }, [open]);

    function closed() {
        setOpen(false);
        // Safari doesn't do this by itself, because it doesn't focus a button that's clicked.
        opener.current?.focus();
    }

    return (
        <>
            <Button
                ref={opener}
                type="button"
                variant="outline"
                size="touch"
                aria-label={`${label} ${name}`}
                aria-haspopup="dialog"
                onClick={() => setOpen(true)}
            >
                {label}
            </Button>
            <dialog
                ref={dialog}
                role="alertdialog"
                aria-labelledby={`${id}-title`}
                aria-describedby={`${id}-text`}
                onClose={closed}
                className="m-auto w-[calc(100%-2rem)] max-w-md rounded-lg border-2 bg-panel p-5 text-foreground backdrop:bg-black/60"
            >
                {open && (
                    <>
                        <h2 id={`${id}-title`} className="text-lg font-medium wrap-anywhere">
                            {label} {name}?
                        </h2>
                        <p id={`${id}-text`} className="mt-2 mb-5">
                            {children}
                        </p>
                        {/* The page behind can't be read while this is open, so a failed try is explained here too. */}
                        <RequestProblem />
                        <div className="flex flex-wrap gap-3">
                            {/* First, so it has focus when the dialog opens. */}
                            <Button
                                type="button"
                                variant="outline"
                                size="touch"
                                onClick={() => dialog.current?.close()}
                            >
                                Cancel
                            </Button>
                            <ChangeButton {...change} variant="destructive" data-testid="confirm">
                                {label}
                            </ChangeButton>
                        </div>
                    </>
                )}
            </dialog>
        </>
    );
}

/** For a friend, or someone who asked. */
export function BlockButton({ id, name, isFriend = false }: { id: number; name: string; isFriend?: boolean }) {
    return (
        <AskFirst
            label="Block"
            name={name}
            change={{ method: 'post', address: '/friends/blocks', data: { person: id } }}
        >
            {isFriend
                ? "You're no longer friends then: neither of you sees the other's stash, wishlist or news."
                : 'Their request goes away.'}{' '}
            They can't find you or ask you. They aren't told. You can unblock them on this page.
        </AskFirst>
    );
}

function FriendRow({ friend: { id, name, username } }: { friend: Friend }) {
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
                <BlockButton id={id} name={name} isFriend />
            </span>
        </li>
    );
}

function BlockedRow({ blocked: { id, username } }: { blocked: BlockedPerson }) {
    const name = username ?? 'Someone who has no username now';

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
export function FriendList({ friends, blocked }: { friends: Friend[]; blocked: BlockedPerson[] }) {
    return (
        <>
            {friends.length > 0 && (
                <section data-testid="friend-list" className="rounded-lg border-2 bg-panel p-4">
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
