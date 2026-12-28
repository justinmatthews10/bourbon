import { Link } from '@inertiajs/react';

import { describeStars, Stars } from '@/components/stars';
import type { FriendOnBourbon } from '@/types/friends';
import type { ShelfState } from '@/types/shelf';

const stateWords: Record<ShelfState, string> = {
    owned: 'Owns it',
    tasted: 'Tasted it',
    wishlist: 'On their wishlist',
};

function Note({ note }: { note: NonNullable<FriendOnBourbon['note']> }) {
    const parts = [
        { label: 'Nose', text: note.nose },
        { label: 'Palate', text: note.palate },
        { label: 'Finish', text: note.finish },
    ];

    return (
        <dl className="mt-1 mb-2 grid gap-2">
            {parts.map(
                ({ label, text }) =>
                    text && (
                        <div key={label}>
                            <dt className="text-sm text-muted-foreground">{label}</dt>
                            <dd className="wrap-anywhere whitespace-pre-line">{text}</dd>
                        </div>
                    ),
            )}
        </dl>
    );
}

/** Which friends own, tasted or want this whiskey (story 8.6). */
export function FriendsOnBourbon({ friends }: { friends: FriendOnBourbon[] }) {
    if (friends.length === 0) return null;

    return (
        <section
            aria-labelledby="friends-on-bourbon"
            data-testid="friends-on-bourbon"
            className="min-w-0 rounded-lg border-2 bg-panel p-4"
        >
            <h2 id="friends-on-bourbon" className="text-lg font-medium">
                Your friends
            </h2>
            <ul className="mt-3">
                {friends.map(({ friend, state, stars, note }) => (
                    <li key={friend.id} data-testid="friend-on-bourbon" className="border-t py-2">
                        <Link
                            href={`/friends/${friend.id}`}
                            className="inline-flex min-h-11 max-w-full flex-wrap items-center gap-x-2 font-medium underline"
                        >
                            <span className="min-w-0 wrap-anywhere">{friend.name}</span>
                            {friend.username && (
                                <span className="text-sm font-normal text-muted-foreground">{friend.username}</span>
                            )}
                        </Link>
                        <p className="flex flex-wrap items-center gap-x-2 gap-y-1">
                            <span>{stateWords[state]}</span>
                            {stars && (
                                <>
                                    <Stars stars={Number(stars)} />
                                    <span>{describeStars(stars)}</span>
                                </>
                            )}
                        </p>
                        {note && <Note note={note} />}
                    </li>
                ))}
            </ul>
        </section>
    );
}
