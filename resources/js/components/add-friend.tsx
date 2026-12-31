import { router } from '@inertiajs/react';
import { useState, type ComponentProps } from 'react';

import { Button } from '@/components/ui/button';
import type { FoundPerson } from '@/types/friends';

type ChangeButtonProps = Omit<ComponentProps<typeof Button>, 'className' | 'disabled' | 'onClick' | 'type'> & {
    address: string;
    method: 'post' | 'put' | 'delete';
    data?: Record<string, string | number>;
    onSending?: (sending: boolean) => void;
};

/**
 * One tap that changes something between two people. The other one can have changed it first, and then the server says
 * "not found", whatever it was. So the page is asked for again, and says that nothing was changed.
 */
export function ChangeButton({ address, method, data, onSending, ...button }: ChangeButtonProps) {
    const [processing, setProcessing] = useState(false);

    const sending = (now: boolean) => {
        setProcessing(now);
        onSending?.(now);
    };

    function send() {
        if (processing) return;
        router.visit(address, {
            method,
            data,
            preserveScroll: true,
            onStart: () => sending(true),
            onFinish: () => sending(false),
            onHttpException: ({ status }) => {
                if (status !== 404) return;
                router.reload({ onSuccess: () => router.flash('gone', true) });

                return false;
            },
        });
    }

    return (
        <Button
            type="button"
            size="touch"
            // Not `disabled`: a try that fails would leave the keyboard nowhere.
            aria-disabled={processing}
            onClick={send}
            {...button}
            className="aria-disabled:opacity-50"
        />
    );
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
