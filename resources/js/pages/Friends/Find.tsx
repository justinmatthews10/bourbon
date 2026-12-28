import { Link } from '@inertiajs/react';
import { useState } from 'react';

import { AddFriend, PersonActions } from '@/components/add-friend';
import { AppLayout } from '@/layouts/app-layout';
import type { FindProps } from '@/types/friends';

const SHORTEST = 3;
const MOST = 10;

function describe(q: string, count: number) {
    if (q.length < SHORTEST) return `Type at least ${SHORTEST} letters.`;
    if (count === 0) return `Nobody here has a username that starts with "${q}".`;
    if (count === MOST) return `The first ${MOST} that start with "${q}". Type more letters to see fewer.`;

    return `${count} ${count === 1 ? 'username starts' : 'usernames start'} with "${q}"`;
}

export default function FriendsFind({ q, found }: FindProps) {
    const [typed, setTyped] = useState(q);
    // Until the answer is there, asking for more letters is out of date.
    const enough = typed.trim().replace(/^@/, '').length >= SHORTEST;

    return (
        <AppLayout title="Add a friend" tabBarAtEnd>
            <div className="mx-auto max-w-[720px]">
                <h1 className="mb-4 font-display text-2xl font-medium">Add a friend</h1>
                <AddFriend q={q} onType={setTyped} />
                <p
                    role="status"
                    data-testid="result-count"
                    className="mt-3 text-sm wrap-anywhere text-muted-foreground"
                >
                    {!(enough && q.length < SHORTEST) && describe(q, found.length)}
                </p>
                {found.length > 0 && (
                    <ul data-testid="found" className="mt-3 rounded-lg border-2 bg-panel">
                        {found.map((person) => (
                            <li
                                key={person.username}
                                data-testid="person"
                                className="flex min-h-17 flex-wrap items-center justify-between gap-x-3 gap-y-1 border-b px-4 py-2 last:border-b-0"
                            >
                                <span className="min-w-0 wrap-anywhere">{person.username}</span>
                                <PersonActions person={person} />
                            </li>
                        ))}
                    </ul>
                )}
                <Link href="/friends" className="mt-4 inline-flex min-h-11 items-center underline">
                    Back to Friends
                </Link>
            </div>
        </AppLayout>
    );
}
