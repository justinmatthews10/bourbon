import { router } from '@inertiajs/react';
import { useEffect, useState } from 'react';

function describe(status: number) {
    if (status === 429) return 'Too many tries. Wait a minute and try again.';
    if (status === 403) return 'This page is out of date. Reload it and try again.';

    return 'Something went wrong on our side. Try again in a minute.';
}

/**
 * Says why a submit got no answer (offline, too many tries, server error). The form keeps what was typed.
 * It sticks to the top of the screen, because the button can be far down a long form.
 */
export function RequestProblem() {
    const [problem, setProblem] = useState('');

    useEffect(() => {
        const stopListening = [
            router.on('start', () => setProblem('')),
            router.on('networkError', (event) => {
                event.preventDefault();
                setProblem("Couldn't reach Bourbon. Check your connection and try again.");
            }),
            router.on('httpException', (event) => {
                event.preventDefault();
                setProblem(describe(event.detail.response.status));
            }),
        ];

        return () => stopListening.forEach((stop) => stop());
    }, []);

    return (
        <p
            role="alert"
            data-testid="request-problem"
            className="sticky top-2 z-20 mb-4 rounded-md border border-destructive bg-panel p-3 text-sm text-destructive empty:sr-only"
        >
            {problem}
        </p>
    );
}
