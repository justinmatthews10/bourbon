import { usePage } from '@inertiajs/react';
import { useEffect, useRef } from 'react';

import { UndoButton } from '@/components/bottle-moves';
import { cn } from '@/lib/utils';
import type { BottleStatus } from '@/types/shelf';

/** A one-time message from the page before. It takes focus so screen readers read it out. */
export function StatusMessage() {
    const { props, flash } = usePage();
    const { status } = props;
    const undo = flash.undo as { bottle: number; shown: BottleStatus } | undefined;
    const message = useRef<HTMLParagraphElement>(null);

    useEffect(() => {
        // On `props`, not `status`: the same message twice in a row is read out twice.
        // One with Undo sticks to the top of the screen, so the list stays where the tap was.
        if (props.status) message.current?.focus({ preventScroll: !!undo });
    }, [props, undo]);

    if (!status) return null;

    return (
        <div
            className={cn(
                'mb-4 flex flex-wrap items-center justify-between gap-x-4 gap-y-2 rounded-md border p-3',
                undo && 'sticky top-2 z-10 border-2 border-primary bg-panel',
            )}
        >
            <p
                ref={message}
                role="status"
                tabIndex={-1}
                data-testid="status"
                className="min-w-0 text-sm wrap-anywhere outline-none"
            >
                {status}
            </p>
            {undo && <UndoButton {...undo} />}
        </div>
    );
}
