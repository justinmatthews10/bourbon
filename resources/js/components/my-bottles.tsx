import { Form, Link } from '@inertiajs/react';
import { Fragment, useEffect, useRef, useState } from 'react';

import { useBottleMoves } from '@/components/bottle-moves';
import { ConfirmRemove } from '@/components/confirm-remove';
import { TodayField } from '@/components/today-field';
import { Button } from '@/components/ui/button';
import { describeDay, localToday } from '@/lib/dates';
import { addAddress, describeBottles, stateNames, statusNames } from '@/lib/shelf';
import type { Bottle, OnShelf, ShelfState } from '@/types/shelf';

interface Bourbon {
    id: number;
    name: string;
}

const MOST_SHOWN = 10;

function ChooseState({ product, shown, state }: { product: Bourbon; shown: ShelfState | null; state: ShelfState }) {
    return (
        <Form action={`/catalog/${product.id}/shelf`} method="post">
            {({ processing }) => (
                <>
                    <input type="hidden" name="shown" value={shown ?? ''} />
                    <input type="hidden" name="state" value={state} />
                    <Button type="submit" variant="outline" size="touch" disabled={processing}>
                        {state === 'wishlist' ? 'Add to wishlist' : 'Mark as tasted'}
                    </Button>
                </>
            )}
        </Form>
    );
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

function describeState({ state, bottles }: OnShelf) {
    if (!state) return 'Not on your shelf';
    const count = (status: Bottle['status']) => bottles.filter((bottle) => bottle.status === status).length;
    const counts = describeBottles({ sealed: count('sealed'), open: count('open'), finished: count('finished') });

    return [state === 'wishlist' ? 'On your wishlist' : stateNames[state], counts].filter(Boolean).join(' · ');
}

/** Whether it's on the person's shelf, and what they can do about it. */
export function ShelfBar({ product, mine }: { product: Bourbon; mine: OnShelf }) {
    const { state, has_history: hasHistory } = mine;

    return (
        <section aria-label="Your shelf" data-testid="shelf-bar" className="mb-4 rounded-lg border-2 bg-panel p-4">
            <p data-testid="shelf-state" className="font-medium">
                {describeState(mine)}
            </p>
            <div className="mt-3 flex flex-wrap gap-2">
                <Button asChild size="touch">
                    <Link href={addAddress(product.id, 'owned')}>
                        {state === 'wishlist' ? 'Found it' : 'Add bottle'}
                    </Link>
                </Button>
                {state !== 'owned' && state !== 'wishlist' && (
                    <ChooseState product={product} shown={state} state="wishlist" />
                )}
                {state !== 'owned' && state !== 'tasted' && (
                    <ChooseState product={product} shown={state} state="tasted" />
                )}
                {state && <TakeOff product={product} state={state} hasHistory={hasHistory} />}
            </div>
            {hasHistory && state !== 'wishlist' && (
                <p className="mt-3 text-sm text-muted-foreground">
                    To take it off your shelf, remove its bottles and tastings first.
                </p>
            )}
        </section>
    );
}

/** Every date stays in one piece when the line is too long. */
function Days({ bottle }: { bottle: Bottle }) {
    const days = [
        { word: 'Bought', day: bottle.purchase_date },
        { word: 'Opened', day: bottle.opened_on },
        { word: 'Finished', day: bottle.finished_on },
    ].flatMap(({ word, day }) => (day ? [`${word} ${describeDay(day)}`] : []));
    if (days.length === 0) return null;

    return (
        <p className="text-sm text-muted-foreground">
            {days.map((day, index) => (
                <Fragment key={day}>
                    {index > 0 && ' · '}
                    <span className="whitespace-nowrap">{day}</span>
                </Fragment>
            ))}
        </p>
    );
}

function BottleRow({ bottle }: { bottle: Bottle }) {
    const { status } = bottle;
    /** `undefined` means today, whenever the tap comes. */
    const [day, setDay] = useState<string>();
    const picking = day !== undefined;
    const pickDay = () => setDay((picked) => picked ?? localToday());
    const { move, undo, processing, error } = useBottleMoves(bottle.id, status, pickDay);
    const dayBox = useRef<HTMLDivElement>(null);

    // The button that asked for it is gone by then.
    useEffect(() => {
        if (picking) dayBox.current?.querySelector('input')?.focus();
    }, [picking]);

    const facts = [`${bottle.size_ml} ml`, bottle.price && `$${bottle.price}`, bottle.store].filter(Boolean);
    // For screen readers, which hear the buttons without the lines above them.
    const which = [statusNames[status].toLowerCase(), 'bottle', bottle.release].filter(Boolean).join(' ');
    const button = { type: 'button', variant: 'outline', size: 'touch', disabled: processing } as const;

    return (
        <li data-testid="bottle" className="border-t py-4 last:pb-0">
            <p className="wrap-anywhere">
                <span className="font-medium">{statusNames[status]}</span>
                {bottle.release && ` · ${bottle.release}`}
            </p>
            <p className="text-sm wrap-anywhere text-muted-foreground">{facts.join(' · ')}</p>
            <Days bottle={bottle} />
            {picking && (
                <div ref={dayBox} className="mt-3 max-w-60">
                    <TodayField
                        name={`day-${bottle.id}`}
                        label={status === 'sealed' ? 'Day you opened or finished it' : 'Day you finished it'}
                        error={error}
                        onChange={setDay}
                    />
                </div>
            )}
            <div className="mt-3 flex flex-wrap items-center gap-2">
                {status === 'sealed' && (
                    <Button {...button} aria-label={`Open this ${which}`} onClick={() => move('open', day)}>
                        Open
                    </Button>
                )}
                {status !== 'finished' && (
                    <Button {...button} aria-label={`Finish this ${which}`} onClick={() => move('finished', day)}>
                        Finish
                    </Button>
                )}
                {status !== 'sealed' && (
                    <Button
                        {...button}
                        aria-label={`Undo ${status === 'open' ? 'opening' : 'finishing'} this ${which}`}
                        onClick={undo}
                    >
                        Undo
                    </Button>
                )}
            </div>
            <div className="mt-1 flex flex-wrap gap-x-5">
                {status !== 'finished' && !picking && (
                    <button
                        type="button"
                        aria-label={`Another day, for this ${which}`}
                        className="inline-flex min-h-11 items-center text-sm underline"
                        onClick={pickDay}
                    >
                        Another day
                    </button>
                )}
                <Link
                    href={`/bottles/${bottle.id}/edit`}
                    aria-label={`Change or remove this ${which}`}
                    className="inline-flex min-h-11 items-center text-sm underline"
                >
                    Change or remove
                </Link>
            </div>
        </li>
    );
}

/** Every bottle of this bourbon the person has or had, finished ones last. */
export function MyBottles({ mine }: { mine: OnShelf }) {
    const [showAll, setShowAll] = useState(false);
    const { bottles } = mine;
    if (bottles.length === 0) return null;
    const shown = showAll ? bottles : bottles.slice(0, MOST_SHOWN);

    return (
        <section aria-labelledby="my-bottles" className="mt-4 min-w-0 rounded-lg border-2 bg-panel p-4">
            <h2 id="my-bottles" className="text-lg font-medium">
                Your bottles
            </h2>
            <ul className="mt-3">
                {shown.map((bottle) => (
                    // A new status starts the row afresh, without a day that was picked for the last one.
                    <BottleRow key={`${bottle.id}-${bottle.status}`} bottle={bottle} />
                ))}
            </ul>
            {shown.length < bottles.length && (
                <Button type="button" variant="outline" size="touch" className="mt-3" onClick={() => setShowAll(true)}>
                    Show all {bottles.length} bottles
                </Button>
            )}
        </section>
    );
}
