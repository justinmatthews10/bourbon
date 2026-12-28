import { Link, router } from '@inertiajs/react';
import { useEffect, useState, type ComponentProps } from 'react';

import { SearchBox } from '@/components/search-box';
import { Button } from '@/components/ui/button';
import type { FoundPerson } from '@/types/friends';

const findAddress = (q: string) => `/friends/find${q && `?${new URLSearchParams({ q })}`}`;

/**
 * Search by username (story 8.2). `/friends/find` has it too, with what was searched for. The Friends page only leads
 * there: a page that changes while someone types would lose their letters.
 */
export function AddFriend({ q }: { q?: string }) {
    // They came here to type.
    useEffect(() => {
        if (q === '') document.getElementById('q')?.focus();
    }, [q]);

    if (q !== undefined) return <SearchBox label="Search by username" q={q} address={findAddress} />;

    return (
        <section className="rounded-lg border-2 bg-panel p-4">
            <h2 className="text-lg font-medium">Add a friend</h2>
            <p className="mt-1 mb-3">You need the first 3 letters of their username.</p>
            <Button asChild size="touch">
                <Link href={findAddress('')}>Search for a username</Link>
            </Button>
        </section>
    );
}

type ChangeButtonProps = Omit<ComponentProps<typeof Button>, 'onClick' | 'type'> & {
    address: string;
    method: 'post' | 'put' | 'delete';
    data?: Record<string, string | number>;
};

/**
 * One tap that changes something between two people. The other one can have changed it first, and then the server says
 * "not found", whatever it was. So the page is asked for again, and says that nothing was changed.
 */
export function ChangeButton({ address, method, data, disabled, ...button }: ChangeButtonProps) {
    const [processing, setProcessing] = useState(false);

    function send() {
        router.visit(address, {
            method,
            data,
            preserveScroll: true,
            onStart: () => setProcessing(true),
            onFinish: () => setProcessing(false),
            onHttpException: ({ status }) => {
                if (status !== 404) return;
                router.reload({ onSuccess: () => router.flash('gone', true) });

                return false;
            },
        });
    }

    return <Button type="button" size="touch" disabled={disabled || processing} onClick={send} {...button} />;
}

/** The one button that fits how things stand with someone. */
export function PersonActions({ person: { username, standing, request } }: { person: FoundPerson }) {
    if (standing === 'friends') return <span className="font-medium">Friends</span>;
    if (standing === 'none') {
        return (
            <ChangeButton
                method="post"
                address="/friends/requests"
                data={{ username }}
                aria-label={`Add ${username}`}
                data-testid="ask"
            >
                Add
            </ChangeButton>
        );
    }

    const address = `/friends/requests/${request}`;
    if (standing === 'asked_me') {
        return (
            <ChangeButton
                method="put"
                address={address}
                data={{ answer: 'accept' }}
                aria-label={`Accept ${username}`}
                data-testid="accept"
            >
                Accept
            </ChangeButton>
        );
    }

    return (
        <span className="flex flex-wrap items-center justify-end gap-x-3 gap-y-1">
            <span className="font-medium">Requested</span>
            <ChangeButton
                method="delete"
                address={address}
                variant="outline"
                aria-label={`Take back your request to ${username}`}
                data-testid="take-back"
            >
                Take back
            </ChangeButton>
        </span>
    );
}
