import { router } from '@inertiajs/react';
import { useState } from 'react';

import { Button } from '@/components/ui/button';
import { localToday } from '@/lib/dates';
import type { BottleStatus } from '@/types/shelf';

/** Moving one bottle to another status. The answer, with its Undo, is the message at the top of the page. */
export function useBottleMoves(bottle: number, shown: BottleStatus, onRefused?: () => void) {
    const [processing, setProcessing] = useState(false);
    const [error, setError] = useState<string>();
    const address = `/bottles/${bottle}/status`;
    const options = {
        preserveScroll: true,
        onStart: () => {
            setProcessing(true);
            setError(undefined);
        },
        onFinish: () => setProcessing(false),
        onError: (errors: Record<string, string>) => {
            setError(Object.values(errors)[0]);
            onRefused?.();
        },
    };

    return {
        processing,
        error,
        /** Without a day, it's the person's today at the moment of the tap. */
        move: (status: 'open' | 'finished', on = localToday()) => router.put(address, { status, shown, on }, options),
        undo: () => router.delete(address, { data: { shown }, ...options }),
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
                onClick={() => move(to)}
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
        <Button type="button" variant="outline" size="touch" disabled={processing} data-testid="undo" onClick={undo}>
            Undo
        </Button>
    );
}
