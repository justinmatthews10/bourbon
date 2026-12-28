import { Link, usePage } from '@inertiajs/react';
import { Fragment, useEffect, useRef, useState } from 'react';
import { flushSync } from 'react-dom';

import { useBottleMoves } from '@/components/bottle-moves';
import { BottlePhoto } from '@/components/bottle-photo';
import { openButtonId, STATUS_ID } from '@/components/status-message';
import { TodayField } from '@/components/today-field';
import { Button } from '@/components/ui/button';
import { describeDay, localToday } from '@/lib/dates';
import { statusNames } from '@/lib/shelf';
import { spokenLetter } from '@/lib/stoppers';
import type { Bottle } from '@/types/shelf';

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

function Facts({ bottle }: { bottle: Bottle }) {
    const facts = [
        `${bottle.size_ml} ml`,
        bottle.price && `$${bottle.price}`,
        bottle.store,
        bottle.stopper_letter && `Stopper ${spokenLetter(bottle.stopper_letter)}`,
    ].filter(Boolean);

    return (
        <>
            <p className="wrap-anywhere">
                <span className="font-medium">{statusNames[bottle.status]}</span>
                {bottle.release && ` · ${bottle.release}`}
            </p>
            <p className="text-sm wrap-anywhere text-muted-foreground">{facts.join(' · ')}</p>
            <Days bottle={bottle} />
        </>
    );
}

interface DayPickerProps {
    bottle: Bottle;
    error?: string;
    onPick: (day: string) => void;
}

function DayPicker({ bottle, error, onPick }: DayPickerProps) {
    const box = useRef<HTMLDivElement>(null);
    const sealed = bottle.status === 'sealed';

    // The button that asked for it is gone by then.
    useEffect(() => box.current?.querySelector('input')?.focus(), []);

    return (
        <div ref={box} className="mt-3 max-w-60">
            <TodayField
                name={`day-${bottle.id}`}
                label={sealed ? 'Day you opened or finished it' : 'Day you finished it'}
                hint={sealed ? 'Then tap Open or Finish.' : 'Then tap Finish.'}
                error={error}
                onChange={onPick}
            />
        </div>
    );
}

const quiet = 'inline-flex min-h-11 items-center text-left text-sm underline';

/** What can be done with one bottle. A new status starts it afresh, without a day that was picked for the last one. */
function Actions({ bottle }: { bottle: Bottle }) {
    const { id, status } = bottle;
    /** `undefined` means today, whenever the tap comes. */
    const [day, setDay] = useState<string>();
    const picking = day !== undefined;
    const pickDay = () => setDay((picked) => picked ?? localToday());
    const { move, undo, processing, error, clearError } = useBottleMoves(id, status, pickDay);
    const dayButton = useRef<HTMLButtonElement>(null);
    const { flash, props } = usePage();
    const justAdded = flash.added === id;
    const { photos } = props;

    // For screen readers, which hear the buttons without the lines above them.
    const which = [statusNames[status].toLowerCase(), 'bottle', bottle.release].filter(Boolean).join(' ');
    const button = { type: 'button', variant: 'outline', size: 'touch', disabled: processing } as const;
    const undoLabel = status === 'open' ? 'Undo opening' : 'Undo finishing';
    const dayLabel = `${status === 'sealed' ? 'Opened or finished' : 'Finished'} on another day`;

    function cancel() {
        clearError();
        // At once: focus that moves later takes the keyboard away from someone already typing.
        flushSync(() => setDay(undefined));
        dayButton.current?.focus();
    }

    return (
        <>
            {picking && <DayPicker bottle={bottle} error={error} onPick={setDay} />}
            <div className="mt-3 flex flex-wrap items-center gap-2">
                {status === 'sealed' && (
                    <Button
                        {...button}
                        id={openButtonId(id)}
                        aria-label={`Open this ${which}`}
                        aria-describedby={justAdded ? STATUS_ID : undefined}
                        onClick={(event) => move(event.currentTarget, 'open', day)}
                    >
                        Open
                    </Button>
                )}
                {status !== 'finished' && (
                    <Button
                        {...button}
                        aria-label={`Finish this ${which}`}
                        onClick={(event) => move(event.currentTarget, 'finished', day)}
                    >
                        Finish
                    </Button>
                )}
                {status !== 'sealed' && !picking && (
                    <Button
                        {...button}
                        aria-label={`${undoLabel} this ${which}`}
                        onClick={(event) => undo(event.currentTarget)}
                    >
                        {undoLabel}
                    </Button>
                )}
                {picking && (
                    <Button {...button} variant="ghost" onClick={cancel}>
                        Cancel
                    </Button>
                )}
            </div>
            <div className="mt-1 flex flex-wrap gap-x-5">
                {status !== 'finished' && !picking && (
                    <button
                        ref={dayButton}
                        type="button"
                        aria-label={`${dayLabel}, this ${which}`}
                        className={quiet}
                        onClick={pickDay}
                    >
                        {dayLabel}
                    </button>
                )}
                <Link href={`/bottles/${id}/edit`} aria-label={`Change or remove this ${which}`} className={quiet}>
                    Change or remove
                </Link>
                {photos && !bottle.photo && (
                    <Link
                        href={`/bottles/${id}/edit#photo`}
                        aria-label={`Add a photo of this ${which}`}
                        className={quiet}
                    >
                        Add a photo
                    </Link>
                )}
            </div>
        </>
    );
}

export function BottleRow({ bottle }: { bottle: Bottle }) {
    return (
        <li data-testid="bottle" className="border-t py-4 last:pb-0">
            <Facts bottle={bottle} />
            {bottle.photo && <BottlePhoto photo={bottle.photo} size="medium" />}
            <Actions key={bottle.status} bottle={bottle} />
        </li>
    );
}
