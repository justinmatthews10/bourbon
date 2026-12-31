import { Link, usePage } from '@inertiajs/react';

import { ChooseState } from '@/components/choose-state';
import { ConfirmRemove } from '@/components/confirm-remove';
import { Button } from '@/components/ui/button';
import { addAddress, describeShelf } from '@/lib/shelf';
import type { OnShelf, ShelfState } from '@/types/shelf';

interface Bourbon {
    id: number;
    name: string;
}

function TakeOff({ product, state, hasHistory }: { product: Bourbon; state: ShelfState; hasHistory: boolean }) {
    const wanted = state === 'wishlist';
    if (hasHistory && !wanted) return null;

    return (
        <ConfirmRemove
            action={`/catalog/${product.id}/shelf`}
            shown={{ shown: state }}
            label={wanted ? 'Take off wishlist' : 'Take off shelf'}
            title={`Take ${product.name} off your ${wanted ? 'wishlist' : 'shelf'}?`}
            confirmLabel="Take it off"
            data-testid="take-off"
        >
            {hasHistory
                ? 'It moves to Tasted, because you have bottles or tastings of it.'
                : 'You can add it again later.'}
        </ConfirmRemove>
    );
}

interface ShelfBarProps {
    product: Bourbon;
    mine: OnShelf;
    onRate: () => void;
}

/** Whether it's on the person's shelf, and what they can do about it. */
export function ShelfBar({ product, mine, onRate }: ShelfBarProps) {
    const { state, has_history: hasHistory } = mine;
    // Right after adding one, it would look as if that still had to be done.
    const { added } = usePage().flash;

    return (
        <section aria-label="Your shelf" data-testid="shelf-bar" className="rounded-lg border-2 bg-panel p-4">
            <p data-testid="shelf-state" className="font-medium">
                {state ? describeShelf(state, mine) : 'Not on your shelf'}
            </p>
            <div className="mt-3 flex flex-wrap gap-2">
                <Button asChild variant={added ? 'outline' : 'default'} size="touch">
                    <Link href={addAddress(product.id, 'owned')}>
                        {state === 'wishlist' ? 'Found it' : 'Add bottle'}
                    </Link>
                </Button>
                <Button type="button" variant="outline" size="touch" data-testid="rate" onClick={onRate}>
                    Rate a pour
                </Button>
                {state !== 'owned' && state !== 'wishlist' && (
                    <ChooseState product={product} shown={state} state="wishlist" />
                )}
                {state !== 'owned' && state !== 'tasted' && (
                    <ChooseState product={product} shown={state} state="tasted" />
                )}
                {state && <TakeOff product={product} state={state} hasHistory={hasHistory} />}
            </div>
        </section>
    );
}
