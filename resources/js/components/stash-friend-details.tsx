import { Link } from '@inertiajs/react';
import { useEffect, useRef } from 'react';

import { AddToWishlist } from '@/components/add-to-wishlist';
import { describeStars, Stars } from '@/components/stars';
import { StopperSet } from '@/components/stopper-set';
import { describeBottles, stateNames } from '@/lib/shelf';
import type { StashBourbon, Whose } from '@/lib/stash';
import type { Stoppers } from '@/lib/stoppers';
import type { FriendNote } from '@/types/friends';
import type { ShelfState } from '@/types/shelf';

const inWords = (state: ShelfState, whoseWishlist: string) =>
    state === 'wishlist' ? `on ${whoseWishlist} wishlist` : stateNames[state].toLowerCase();

function StarsInWords({ stars }: { stars: string }) {
    return (
        <p className="mt-1 flex items-center gap-2">
            <Stars stars={Number(stars)} /> {describeStars(stars)}
        </p>
    );
}

function Note({ note }: { note: FriendNote }) {
    const parts = [
        ['Nose', note.nose],
        ['Palate', note.palate],
        ['Finish', note.finish],
    ];

    return (
        <dl data-testid="friend-note" className="mt-2 grid gap-1">
            {parts.map(
                ([label, text]) =>
                    text && (
                        <div key={label}>
                            <dt className="inline text-sm text-muted-foreground">{label}: </dt>
                            <dd className="inline wrap-anywhere whitespace-pre-line text-tip-gold italic">“{text}”</dd>
                        </div>
                    ),
            )}
        </dl>
    );
}

interface FriendFactsProps {
    bourbon: StashBourbon;
    stoppers: Stoppers;
    whose: Whose;
    canAdd: boolean;
    /** Over the page, where the page's own message can't be read. */
    inSheet: boolean;
}

/** In the details of a friend's whiskey: what they have and said of it, and then what the person looking has. */
export function FriendFacts({ bourbon, stoppers, whose, canAdd, inSheet }: FriendFactsProps) {
    const { id, name, state, my_rating: rating, flavors = [], note, mine } = bourbon;

    return (
        <>
            <div className="mt-3 border-t pt-3">
                <p data-testid="details-shelf" className="font-medium wrap-anywhere text-tip-gold">
                    {whose.name}: {describeBottles(bourbon) || inWords(state, 'their')}
                </p>
                {rating ? <StarsInWords stars={rating} /> : whose.showsStash && <p className="mt-1">Not rated yet</p>}
                {flavors.length > 0 && (
                    <p data-testid="friend-flavors" className="mt-1">
                        {flavors.join(', ')}
                    </p>
                )}
                {note && <Note note={note} />}
                {bourbon.has_stopper_letter && stoppers && <StopperSet key={id} stoppers={stoppers} whose={whose} />}
            </div>
            {!whose.preview && (
                <div className="mt-3 border-t pt-3">
                    <YourSide key={id} mine={mine} takesFocus={inSheet} />
                    <div className="mt-3 flex flex-wrap items-center gap-x-3 gap-y-2">
                        {canAdd && !mine && (
                            <AddToWishlist
                                product={bourbon}
                                className="border-primary bg-primary text-primary-foreground hover:bg-primary/90 hover:text-primary-foreground dark:border-primary dark:bg-primary dark:hover:bg-primary/90"
                            />
                        )}
                        <Link
                            href={`/catalog/${id}`}
                            aria-label={`More about it: ${name}`}
                            className="inline-flex min-h-11 items-center underline"
                        >
                            More about it
                        </Link>
                    </div>
                </div>
            )}
        </>
    );
}

function YourSide({ mine, takesFocus }: { mine: StashBourbon['mine']; takesFocus: boolean }) {
    const line = useRef<HTMLParagraphElement>(null);
    const hadIt = useRef(!!mine);

    // It was just added, and the button for that is gone. This is what came of it, so it's read out.
    useEffect(() => {
        if (mine && !hadIt.current && takesFocus) line.current?.focus({ preventScroll: true });
        hadIt.current = !!mine;
    }, [mine, takesFocus]);

    return (
        <div data-testid="your-side">
            <p ref={line} tabIndex={-1} className="font-medium text-tip-gold outline-none">
                You: {mine ? inWords(mine.state, 'your') : 'not on your shelf yet'}
            </p>
            {mine?.rating && <StarsInWords stars={mine.rating} />}
        </div>
    );
}
