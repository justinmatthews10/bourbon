import { Link, usePage } from '@inertiajs/react';
import { useEffect, useRef } from 'react';

import { UndoButton } from '@/components/bottle-moves';
import { Button } from '@/components/ui/button';
import { useRoomForBar } from '@/lib/room-for-bar';
import { rateAddress } from '@/lib/shelf';
import { cn } from '@/lib/utils';

export const STATUS_ID = 'status-message';

export const openButtonId = (bottle: number) => `open-${bottle}`;

/** Fields someone can be filling in while an earlier tap, or a photo, is still being saved. */
const TYPING = 'textarea, select, input:not([type=file])';

/** A one-time message from the page before. It takes focus so screen readers read it out, but not from someone typing. */
export function StatusMessage() {
    const { props, flash } = usePage();
    const { undo, added, rate, gone, no_friend_page: noFriendPage } = flash;
    const status = gone
        ? 'That was removed already, so nothing was changed.'
        : noFriendPage
          ? "That page isn't there for you anymore."
          : props.status;
    // It then sticks to the top of the screen, because the page isn't at its top.
    const sticks = !!(undo || flash.stays || added || gone || noFriendPage);
    const bar = useRef<HTMLDivElement>(null);
    const message = useRef<HTMLParagraphElement>(null);
    useRoomForBar(bar, sticks && !!status);

    useEffect(() => {
        // A bottle that was just added is ready to open. Its button is described by the message, so that's read out too.
        const open = added && document.getElementById(openButtonId(added));
        if (open) {
            open.scrollIntoView({ block: 'nearest' });
            open.focus({ preventScroll: true });
        } else if (!(sticks && document.activeElement?.matches(TYPING))) {
            message.current?.focus({ preventScroll: sticks });
        }
        // On `props`, not `status`: the same message twice in a row is read out twice.
    }, [props, added, sticks]);

    if (!status) return null;

    return (
        <div
            ref={bar}
            className={cn(
                'mb-4 flex flex-wrap items-center justify-between gap-x-4 gap-y-2 rounded-md border p-3',
                sticks && 'sticky top-2 z-10 border-2 border-primary bg-panel',
            )}
        >
            <p
                ref={message}
                id={STATUS_ID}
                role="status"
                tabIndex={-1}
                data-testid="status"
                className="min-w-0 text-sm wrap-anywhere outline-none"
            >
                {status}
            </p>
            {undo && <UndoButton {...undo} />}
            {rate && (
                <Button asChild variant="outline" size="touch">
                    <Link href={rateAddress(rate)}>Rate a pour</Link>
                </Button>
            )}
        </div>
    );
}
