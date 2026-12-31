import { Link, usePage } from '@inertiajs/react';
import { useEffect, useState } from 'react';

import { ChangeButton, PersonActions } from '@/components/add-friend';
import { BackHeading } from '@/components/back-heading';
import { PersonRow, personName } from '@/components/person-row';
import { SearchBox } from '@/components/search-box';
import { ShareLink } from '@/components/share-link';
import { AppLayout } from '@/layouts/app-layout';
import type { FindProps, FoundPerson, SentRequest } from '@/types/friends';

const SHORTEST = 3;
const MOST = 10;
const panel = 'rounded-lg border-2 bg-panel p-4';

const findAddress = (q: string) => `/friends/find${q && `?${new URLSearchParams({ q })}`}`;

function describe(q: string, count: number) {
    if (q.length < SHORTEST) return `Type at least ${SHORTEST} letters.`;
    if (count === 0) return `Nobody here has a username that starts with "${q}".`;
    if (count === MOST) return `The first ${MOST} that start with "${q}". Type more letters to see fewer.`;

    return `${count} ${count === 1 ? 'username starts' : 'usernames start'} with "${q}"`;
}

function Search({ q, found }: { q: string; found: FoundPerson[] }) {
    const { props, flash } = usePage();
    const [typed, setTyped] = useState(q);
    // Until the answer is there, asking for more letters is out of date.
    const enough = typed.trim().replace(/^@/, '').length >= SHORTEST;

    // They came here to type, unless there's a message to hear first.
    const mayFocus = q === '' && !props.status && !flash.gone;
    useEffect(() => {
        if (mayFocus) document.getElementById('q')?.focus();
    }, [mayFocus]);

    return (
        <section aria-labelledby="find" className={panel}>
            <h2 id="find" className="mb-3 text-lg font-medium">
                Find them by username
            </h2>
            <SearchBox label="Username" q={q} address={findAddress} onType={setTyped} />
            <p role="status" data-testid="result-count" className="mt-2 text-sm wrap-anywhere text-muted-foreground">
                {!(enough && q.length < SHORTEST) && describe(q, found.length)}
            </p>
            {found.length > 0 && (
                <ul data-testid="found" className="mt-3">
                    {found.map((person) => (
                        <PersonRow key={person.username} username={person.username} data-testid="person">
                            <PersonActions person={person} />
                        </PersonRow>
                    ))}
                </ul>
            )}
        </section>
    );
}

function YourLink({ url }: { url: string | null }) {
    if (url === null) {
        return (
            <section aria-labelledby="your-link" data-testid="pick-first" className={panel}>
                <h2 id="your-link" className="text-lg font-medium">
                    Pick a username first
                </h2>
                <p className="mt-1">
                    People have to see who asks.{' '}
                    <Link href="/friends" className="inline-flex min-h-11 items-center underline">
                        Pick yours on Friends
                    </Link>
                </p>
            </section>
        );
    }

    return (
        <section aria-labelledby="your-link" className={panel}>
            <h2 id="your-link" className="text-lg font-medium">
                Or send your link
            </h2>
            <p className="mt-1">They open it, then ask you. You still choose who to accept.</p>
            <p data-testid="own-username" className="my-3 font-medium wrap-anywhere">
                @{url.split('/').pop()}
            </p>
            <ShareLink url={url} />
        </section>
    );
}

/** Says the same for someone who said no: nobody is told (decisions.md M). */
function Waiting({ sent }: { sent: SentRequest[] }) {
    return (
        <section aria-labelledby="waiting" data-testid="waiting" className={panel}>
            <h2 id="waiting" className="mb-3 text-lg font-medium">
                Waiting for an answer
            </h2>
            <ul>
                {sent.map(({ id, username }) => (
                    <PersonRow key={id} username={username} data-testid="sent-request">
                        <ChangeButton
                            method="delete"
                            address={`/friends/requests/${id}`}
                            variant="outline"
                            aria-label={`Take back your request to ${personName(username)}`}
                        >
                            Take back
                        </ChangeButton>
                    </PersonRow>
                ))}
            </ul>
        </section>
    );
}

/** Search, the person's own link, and whom they asked (story 8.8). */
export default function FriendsFind({ q, found, share_url: url, sent }: FindProps) {
    return (
        <AppLayout title="Add a friend">
            <div className="mx-auto grid max-w-[720px] gap-4">
                <BackHeading title="Add a friend" />
                <Search q={q} found={found} />
                <YourLink url={url} />
                {sent.length > 0 && <Waiting sent={sent} />}
            </div>
        </AppLayout>
    );
}
