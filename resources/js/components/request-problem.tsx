import { router } from '@inertiajs/react';
import { useEffect, useRef, useState } from 'react';

import { useAppName } from '@/lib/app-name';
import { notice } from '@/lib/notice';
import { useRoomForBar } from '@/lib/room-for-bar';
import { cn } from '@/lib/utils';

function describe(status: number) {
    if (status === 429) return 'Too many tries. Wait a minute and try again.';
    if (status === 403) return 'This page is out of date. Reload it and try again.';

    return 'Something went wrong on our side. Try again in a minute.';
}

/** The last one that these answered. There can be two on the screen: the page's, and one in an open dialog. */
let answered: Event | undefined;

/**
 * Says why a submit got no answer (offline, too many tries, server error). The form keeps what was typed.
 * It sticks to the top of the screen, because the button can be far down a long form.
 */
export function RequestProblem() {
    const name = useAppName();
    const [problem, setProblem] = useState('');
    const bar = useRef<HTMLParagraphElement>(null);
    useRoomForBar(bar, problem !== '');

    useEffect(() => {
        const stopListening = [
            router.on('start', () => setProblem('')),
            router.on('networkError', (event) => {
                event.preventDefault();
                setProblem(`Couldn't reach ${name}. Check your connection and try again.`);
            }),
            router.on('httpException', (event) => {
                // Someone else has an answer to it already.
                if (event.defaultPrevented && event !== answered) return;
                answered = event;
                event.preventDefault();
                setProblem(describe(event.detail.response.status));
            }),
        ];

        return () => stopListening.forEach((stop) => stop());
    }, [name]);

    return (
        <p
            ref={bar}
            role="alert"
            data-testid="request-problem"
            className={cn(
                notice,
                // Below a button that floats beside it, such as Close.
                'sticky top-2 z-20 clear-both mb-4 border-r-4 border-destructive bg-panel text-destructive shadow-lg empty:sr-only',
            )}
        >
            {problem}
        </p>
    );
}
