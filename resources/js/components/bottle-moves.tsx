import { router } from '@inertiajs/react';
import { useState } from 'react';

import { Button } from '@/components/ui/button';
import { localToday, tooLate } from '@/lib/dates';
import type { BottleStatus } from '@/types/shelf';

/** The message that comes back sticks to the top of the screen. What was tapped moves out from behind it. */
function keepInSight(row: Element | null) {
    window.requestAnimationFrame(() => {
        const place = row?.getBoundingClientRect();
        // Gone from the list, or moved far away in it: the page doesn't go after it.
        if (place && place.bottom > 0 && place.top < window.innerHeight) row!.scrollIntoView({ block: 'nearest' });
    });
}

/** Moving one bottle to another status. The answer, with its Undo, is the message at the top of the page. */
export function useBottleMoves(bottle: number, shown: BottleStatus, onRefused?: () => void) {
    const [processing, setProcessing] = useState(false);
    const [error, setError] = useState<string>();
    const address = `/bottles/${bottle}/status`;
    const refuse = (problem: string) => {
        setError(problem);
        onRefused?.();
    };
    const options = (tapped: Element) => {
        const row = tapped.closest('li');

        return {
            preserveScroll: true,
            onStart: () => {
                setProcessing(true);
                setError(undefined);
            },
            onFinish: () => setProcessing(false),
            onSuccess: () => keepInSight(row),
            onError: (errors: Record<string, string>) => refuse(Object.values(errors)[0]),
        };
    };

    return {
        processing,
        error,
        clearError: () => setError(undefined),
        /** Without a day, it's the person's today at the moment of the tap. */
        move: (tapped: Element, status: 'open' | 'finished', on = localToday()) => {
            const problem = tooLate(on);
            if (problem) refuse(problem);
            else router.put(address, { status, shown, on }, options(tapped));
        },
        undo: (tapped: Element) => router.delete(address, { data: { shown }, ...options(tapped) }),
    };
}

/** One tap in a list, about one of the bourbon's bottles. */
export function MoveButton({
    bottle,
    to,
    several,
    name,
}: {
    bottle: number;
    to: 'open' | 'finished';
    /** The bourbon has more than one this could be about. */
    several: boolean;
    name: string;
}) {
    const { move, processing, error } = useBottleMoves(bottle, to === 'open' ? 'sealed' : 'open');
    const label = `${to === 'open' ? 'Open' : 'Finish'}${several ? ' one' : ''}`;

    return (
        <>
            <Button
                type="button"
                variant="outline"
                size="touch"
                disabled={processing}
                aria-label={`${label}: ${name}`}
                onClick={(event) => move(event.currentTarget, to)}
            >
                {label}
            </Button>
            {error && (
                <p role="alert" className="basis-full text-sm text-destructive">
                    {error} You can pick another day on the bourbon's page.
                </p>
            )}
        </>
    );
}

export function UndoButton({ bottle, shown }: { bottle: number; shown: BottleStatus }) {
    const { undo, processing } = useBottleMoves(bottle, shown);

    return (
        <Button
            type="button"
            variant="outline"
            size="touch"
            disabled={processing}
            data-testid="undo"
            onClick={(event) => undo(event.currentTarget)}
        >
            Undo
        </Button>
    );
}
