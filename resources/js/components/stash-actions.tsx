import { Link } from '@inertiajs/react';

import { MoveButton } from '@/components/bottle-moves';
import { ChooseState } from '@/components/choose-state';
import { Button } from '@/components/ui/button';
import { addAddress } from '@/lib/shelf';
import type { StashBourbon } from '@/lib/stash';

/** What one tap does with a bourbon on the shelf. On the Finished tab, that's getting another one. */
export function StashActions({ bourbon, onFinished = false }: { bourbon: StashBourbon; onFinished?: boolean }) {
    const { id, name, state, next_to_open: toOpen, next_to_finish: toFinish } = bourbon;
    const onWishlist = state === 'wishlist' && !onFinished;
    const addLabel = onWishlist ? 'Found it' : 'Add bottle';

    return (
        <div className="flex flex-wrap gap-2">
            {toOpen && !onFinished && (
                <MoveButton key={`open-${toOpen}`} bottle={toOpen} to="open" several={bourbon.sealed > 1} name={name} />
            )}
            {toFinish && !onFinished && (
                <MoveButton
                    key={`finish-${toFinish}`}
                    bottle={toFinish}
                    to="finished"
                    several={bourbon.open > 1}
                    name={name}
                />
            )}
            {(state !== 'owned' || onFinished) && (
                <Button asChild variant="outline" size="touch">
                    <Link href={addAddress(id, 'owned')} aria-label={`${addLabel}: ${name}`}>
                        {addLabel}
                    </Link>
                </Button>
            )}
            {onFinished && state === 'tasted' && <ChooseState product={bourbon} shown={state} state="wishlist" stay />}
            {onWishlist && <ChooseState product={bourbon} shown={state} state="tasted" stay />}
        </div>
    );
}
