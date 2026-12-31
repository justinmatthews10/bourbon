import { Link } from '@inertiajs/react';
import * as React from 'react';

import { FILTERS_BUTTON_ID } from '@/components/filter-controls';
import { Rarity, rarityColor } from '@/components/rarity';
import { RequestProblem } from '@/components/request-problem';
import { ReviewBadge } from '@/components/review-badge';
import { StashActions } from '@/components/stash-actions';
import { FriendFacts } from '@/components/stash-friend-details';
import { StashPicture } from '@/components/stash-picture';
import { describeStars, Stars } from '@/components/stars';
import { StopperSet } from '@/components/stopper-set';
import { Button } from '@/components/ui/button';
import { describeAge, describeMashbill, styleNames } from '@/lib/bourbon';
import { describeFinished, describeShelf } from '@/lib/shelf';
import { MINE, type StashBourbon, type Whose } from '@/lib/stash';
import { slotId, type StashDetails } from '@/lib/stash-details';
import type { Stoppers } from '@/lib/stoppers';
import { cn } from '@/lib/utils';

interface FactsProps {
    bourbon: StashBourbon;
    stoppers: Stoppers;
    withActions: boolean;
    onFinished: boolean;
    whose: Whose;
    inSheet?: boolean;
    headingId: string;
}

/** Only what's on the label or in the person's own records, in the order of design.md. */
function Facts({ bourbon, stoppers, withActions, onFinished, whose, inSheet = false, headingId }: FactsProps) {
    const { availability, my_rating: rating } = bourbon;

    return (
        <>
            <div className="flex items-start gap-3">
                <StashPicture bourbon={bourbon} empty={onFinished} className="h-24 w-18 shrink-0" />
                <div className="min-w-0">
                    <h2
                        id={headingId}
                        className={cn(
                            'font-display text-lg font-medium wrap-anywhere',
                            availability && rarityColor(availability),
                        )}
                    >
                        {bourbon.name}
                    </h2>
                    {availability && <Rarity availability={availability} />}
                    {bourbon.review && <ReviewBadge review={bourbon.review} />}
                </div>
            </div>
            {bourbon.styles.length > 0 && (
                <p className="mt-3">{bourbon.styles.map((style) => styleNames[style]).join(', ')}</p>
            )}
            <p>
                {bourbon.proof} proof · {describeAge(bourbon.age_years)}
            </p>
            {(bourbon.mashbill || !bourbon.review) && (
                <p className="text-muted-foreground">Mashbill: {describeMashbill(bourbon.mashbill)}</p>
            )}
            {whose.theirs ? (
                <FriendFacts
                    bourbon={bourbon}
                    stoppers={stoppers}
                    whose={whose}
                    canAdd={withActions}
                    inSheet={inSheet}
                />
            ) : (
                <div className="mt-3 border-t pt-3">
                    <p data-testid="details-shelf" className="font-medium text-tip-gold">
                        {onFinished ? describeFinished(bourbon) : describeShelf(bourbon.state, bourbon)}
                    </p>
                    <p className="mt-1 flex items-center gap-2">
                        {rating && <Stars stars={Number(rating)} />}
                        {rating ? `Your rating: ${describeStars(rating)}` : 'Not rated yet'}
                    </p>
                    {bourbon.has_stopper_letter && stoppers && (
                        <StopperSet key={bourbon.id} stoppers={stoppers} whose={whose} />
                    )}
                    <div className="mt-3 grid gap-2">
                        {withActions && <StashActions bourbon={bourbon} onFinished={onFinished} />}
                        <Link
                            href={`/catalog/${bourbon.id}`}
                            aria-label={`Bottles, tastings and more: ${bourbon.name}`}
                            className="inline-flex min-h-11 items-center underline"
                        >
                            Bottles, tastings and more
                        </Link>
                    </div>
                </div>
            )}
            {availability === 'everyday' && (
                <p className="mt-1 text-sm text-muted-foreground">Sell price: none. This app doesn't do trading.</p>
            )}
        </>
    );
}

interface DockedDetailsProps {
    details: StashDetails;
    stoppers: Stoppers;
    /** In the grid, where a click keeps one here. */
    canKeep: boolean;
    onFinished?: boolean;
    whose?: Whose;
}

/** On a wide screen: always there, beside the stash. Dark in light mode too, so everything on it uses the dark colors. */
export function DockedDetails({ details, stoppers, canKeep, onFinished = false, whose = MINE }: DockedDetailsProps) {
    const id = React.useId();
    const { shown, kept } = details;
    // Beside a list, the buttons are in the rows. A friend's rows have none.
    const withActions = canKeep ? !!kept : whose.theirs;
    const hasActions = !whose.theirs || (!whose.preview && !shown?.mine);

    return (
        <aside aria-label="Details">
            <div
                data-details
                data-testid="details"
                className="dark sticky top-[max(1rem,var(--bar-room,0px))] max-h-[calc(100svh-1rem-max(1rem,var(--bar-room,0px)))] overflow-y-auto rounded-lg border-2 bg-tip p-4 text-tip-ink"
            >
                {shown ? (
                    <div
                        id={DOCKED_ID}
                        role="group"
                        tabIndex={-1}
                        aria-labelledby={id}
                        className="focus-visible:outline-2 focus-visible:outline-offset-4 focus-visible:outline-ring"
                    >
                        <Facts
                            bourbon={shown}
                            stoppers={stoppers}
                            withActions={withActions}
                            onFinished={onFinished}
                            whose={whose}
                            headingId={id}
                        />
                        {canKeep && !kept && (
                            <p className="mt-2 text-sm text-muted-foreground">
                                Click it to keep it here
                                {hasActions && ` and get its ${whose.theirs ? 'button' : 'buttons'}`}.
                            </p>
                        )}
                    </div>
                ) : (
                    <p className="text-sm text-muted-foreground">
                        {canKeep
                            ? 'Point at a bottle to see it here. Click it to keep it here, and again to let it go. With the keyboard, the arrow keys move between bottles, Enter keeps one, and Esc lets it go.'
                            : 'Point at a whiskey to see it here.'}
                    </p>
                )}
            </div>
        </aside>
    );
}

export const DOCKED_ID = 'docked-details';

interface DetailsSheetProps {
    bourbon: StashBourbon;
    stoppers: Stoppers;
    onFinished?: boolean;
    whose?: Whose;
    onClose: () => void;
}

/** On a phone or tablet: over the page, from the bottom. */
export function DetailsSheet({ bourbon, stoppers, onFinished = false, whose = MINE, onClose }: DetailsSheetProps) {
    const id = React.useId();
    const dialog = React.useRef<HTMLDialogElement>(null);
    const answered = React.useRef(false);
    const { state, sealed, open, finished } = bourbon;

    // The browser's own dialog: it keeps focus inside and closes on Esc.
    React.useEffect(() => dialog.current?.showModal(), []);

    // A bottle was opened or finished. The page's message has the Undo, so make way for it before it takes focus.
    const before = React.useRef([state, sealed, open, finished].join());
    React.useLayoutEffect(() => {
        const now = [state, sealed, open, finished].join();
        if (before.current === now) return;
        answered.current = true;
        dialog.current?.close();
    }, [state, sealed, open, finished]);

    function closed() {
        onClose();
        // Safari doesn't do this by itself, because it doesn't focus a button that's tapped.
        if (answered.current) return;
        // "New to you" is on, and it just went on the wishlist: then it has no slot any more.
        const slot = document.getElementById(slotId(bourbon.id)) ?? document.getElementById(FILTERS_BUTTON_ID);
        slot?.focus();
    }

    return (
        <dialog
            ref={dialog}
            aria-labelledby={id}
            data-testid="details-sheet"
            onClose={closed}
            // Only the area around it is the dialog itself.
            onClick={(event) => event.target === event.currentTarget && dialog.current?.close()}
            className="dark mx-auto mt-auto mb-0 max-h-[88svh] w-full max-w-[720px] overflow-y-auto overscroll-contain rounded-t-lg border-2 border-b-0 bg-tip text-tip-ink backdrop:bg-black/60"
        >
            <div className="p-4 pb-[calc(1rem+env(safe-area-inset-bottom))]">
                <div className="float-right -mt-2 -mr-2 ml-2">
                    <Button type="button" variant="ghost" size="touch" onClick={() => dialog.current?.close()}>
                        Close
                    </Button>
                </div>
                {/* The page behind can't be read while this is open. */}
                <RequestProblem />
                <Facts
                    bourbon={bourbon}
                    stoppers={stoppers}
                    withActions
                    onFinished={onFinished}
                    whose={whose}
                    inSheet
                    headingId={id}
                />
            </div>
        </dialog>
    );
}
