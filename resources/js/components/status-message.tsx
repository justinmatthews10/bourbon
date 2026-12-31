import { Link, usePage } from '@inertiajs/react';
import { useEffect, useRef } from 'react';

import { AddedPanel, SentPanel } from '@/components/added-panel';
import { UndoButton } from '@/components/bottle-moves';
import { Button } from '@/components/ui/button';
import { notice } from '@/lib/notice';
import { useRoomForBar } from '@/lib/room-for-bar';
import { rateAddress } from '@/lib/shelf';
import { cn } from '@/lib/utils';

/** Fields someone can be filling in while an earlier tap, or a photo, is still being saved. */
const TYPING = 'textarea, select, input:not([type=file])';

/** A one-time message from the page before. It takes focus so screen readers read it out, but not from someone typing. */
export function StatusMessage() {
    const { props, flash } = usePage();
    const { undo, added, sent, rate, gone, no_friend_page: noFriendPage } = flash;
    const status = gone
        ? 'That was removed already, so nothing was changed.'
        : noFriendPage
          ? "That page isn't there for you anymore."
          : (added?.message ?? props.status);
    const panel = !!(added || sent);
    // It then sticks to the top of the screen, because the page isn't at its top.
    const sticks = !!(undo || flash.stays || gone || noFriendPage);
    const bar = useRef<HTMLDivElement>(null);
    const message = useRef<HTMLParagraphElement>(null);
    useRoomForBar(bar, sticks && !!status);

    useEffect(() => {
        // The form before it can have been scrolled down.
        if (panel) bar.current?.scrollIntoView({ block: 'nearest' });
        if (!(sticks && document.activeElement?.matches(TYPING))) {
            message.current?.focus({ preventScroll: sticks || panel });
        }
        // On `props`, not `status`: the same message twice in a row is read out twice.
    }, [props, panel, sticks]);

    if (!status) return null;
    if (added) return <AddedPanel ref={bar} message={message} added={added} />;
    if (sent) return <SentPanel ref={bar} message={message} text={status} sent={sent} />;

    return (
        <div
            ref={bar}
            className={cn(
                notice,
                'mb-4 flex flex-wrap items-center justify-between gap-x-4 gap-y-2 border-primary bg-slot',
                // On top of anything, so its other side and a shadow set it apart. In the dark a shadow alone doesn't.
                sticks && 'sticky top-2 z-10 border-r-4 shadow-lg',
            )}
        >
            <p
                ref={message}
                role="status"
                tabIndex={-1}
                data-testid="status"
                className="min-w-0 wrap-anywhere outline-none"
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
