import { useId, useState } from 'react';

import { statusNames } from '@/lib/shelf';
import { MINE, type Whose } from '@/lib/stash';
import {
    countStoppers,
    missingLetters,
    spareLetters,
    spokenLetter,
    stopperLetters,
    type Stopper,
    type StopperLetter,
} from '@/lib/stoppers';
import { cn } from '@/lib/utils';

/** "horse-human" from Material Design Icons (Pictogrammers), Apache License 2.0. Not the real stopper's figure. */
const rider =
    'M10 3.5C10 2.67 10.67 2 11.5 2S13 2.67 13 3.5 12.33 5 11.5 5 10 4.33 10 3.5M22 8V11.5L20.97 11.85C20.8 13.06 19.76 14 18.5 14H18.42C18.28 14.68 17.95 15.29 17.5 15.78V22H15V17C14.92 17 14.84 17 14.75 17C14.54 17 14.33 16.97 14.13 16.94L9.69 16.2L8.57 18.21L9.32 22H6.78L6 18.25C5.97 17.95 6 17.65 6.16 17.39L7.18 15.58C6.2 15.03 5.53 14 5.5 12.81C5.46 12.96 5.44 13.18 5.47 13.5C5.5 13.94 5.61 14.59 5.54 15.31C5.5 16.03 5.17 16.77 4.75 17.26C4.32 17.75 3.85 18.09 3.35 18.35L2.65 17.65C2.84 17.18 3.03 16.76 3.07 16.37C3.13 16 3.06 15.7 2.95 15.43L2.42 14.3C2.21 13.79 1.95 13.05 2 12.18C2.03 11.33 2.5 10.22 3.39 9.61C4.29 9 5.26 8.91 6.05 9.08C6.55 9.18 7.06 9.42 7.5 9.76C7.87 9.59 8.3 9.5 8.75 9.5H9V8.11C9 7.11 9.68 6.19 10.66 6.03C11.92 5.82 13 6.79 13 8V9.5H14.5V9C14.5 6.79 16.29 5 18.5 5H22L21.11 6.34C21.65 6.7 22 7.31 22 8Z';

function Rider({ found }: { found: boolean }) {
    return (
        <svg
            aria-hidden="true"
            viewBox="1 1 22 21.2"
            className={cn(
                'mx-auto block w-full max-w-9',
                found ? 'fill-tip-gold' : 'fill-none stroke-muted-foreground [stroke-dasharray:1.6_1.2]',
            )}
        >
            <path d={rider} />
        </svg>
    );
}

const describeFrom = ({ letter, whiskey, status }: Stopper) =>
    `${spokenLetter(letter)}: from ${whiskey}, ${statusNames[status].toLowerCase()}.`;

const capitalized = (text: string) => text.charAt(0).toUpperCase() + text.slice(1);

interface PieceProps {
    letter: StopperLetter;
    found: boolean;
    /** Then all of them stand on the stave, and need no base of their own. */
    complete: boolean;
    chosen: boolean;
    onChoose: () => void;
}

function Piece({ letter, found, complete, chosen, onChoose }: PieceProps) {
    return (
        <button
            type="button"
            aria-pressed={chosen}
            aria-label={`${capitalized(spokenLetter(letter))}, ${found ? 'found' : 'not found yet'}`}
            data-testid="stopper"
            onClick={onChoose}
            className="relative grid min-h-16 content-end gap-0.5 rounded-sm px-0.5 pt-1 pb-1.5 outline-none focus-visible:ring-[3px] focus-visible:ring-ring aria-pressed:bg-tip-gold/20"
        >
            <Rider found={found} />
            <span
                className={cn(
                    'flex h-6 items-center justify-center rounded-sm font-display text-base font-medium',
                    complete
                        ? 'text-(--bottle-label)'
                        : found
                          ? 'border-2 bg-slot'
                          : 'border-2 border-dashed border-muted-foreground text-muted-foreground',
                )}
            >
                {letter}
            </span>
        </button>
    );
}

/** Our own drawing of the barrel stave a full set stands on. */
function Stave() {
    return (
        <svg
            aria-hidden="true"
            data-testid="stave"
            viewBox="0 0 330 40"
            preserveAspectRatio="none"
            className="absolute inset-x-0 bottom-0 h-9 w-full fill-(--stave)"
        >
            <path d="M4 5Q165 -4 326 5L330 21L326 35Q165 44 4 35L0 21Z" />
        </svg>
    );
}

/** The letters of someone's Blanton's stoppers, in the details. Always on the dark background of those. */
export function StopperSet({ stoppers, whose = MINE }: { stoppers: Stopper[]; whose?: Whose }) {
    const id = useId();
    const [chosen, setChosen] = useState<StopperLetter | null>(null);
    const complete = stoppers.length === stopperLetters.length;
    const stopper = stoppers.find(({ letter }) => letter === chosen);
    const spares = spareLetters(stoppers);
    // A friend without any may just have finished them.
    if (whose.theirs && stoppers.length === 0) return null;

    function describe() {
        if (stopper) return capitalized(describeFrom(stopper));
        if (chosen) return `${capitalized(spokenLetter(chosen))}: not found yet.`;
        if (stoppers.length === 0)
            return 'Add a letter with a new bottle, or with "Change or remove" next to one you have.';

        return complete ? 'All eight letters.' : `Still to find: ${missingLetters(stoppers)}.`;
    }

    return (
        <section aria-labelledby={id} data-testid="stopper-set" className="mt-3 border-t pt-3">
            <h3 id={id} className="font-medium text-tip-gold">
                {complete
                    ? "Blanton's set complete"
                    : `Blanton's stoppers (${countStoppers(stoppers) ?? `0 of ${stopperLetters.length}`})`}
            </h3>
            {/* Wider than the text, so each one is easy to tap on a phone. */}
            <div className="relative -mx-2 mt-1">
                {complete && <Stave />}
                <div role="group" aria-labelledby={id} className="grid grid-cols-8">
                    {stopperLetters.map((letter) => (
                        <Piece
                            key={letter}
                            letter={letter}
                            found={stoppers.some((stopper) => stopper.letter === letter)}
                            complete={complete}
                            chosen={chosen === letter}
                            onChoose={() => setChosen(chosen === letter ? null : letter)}
                        />
                    ))}
                </div>
            </div>
            <p role="status" data-testid="stopper-note" className="mt-2 text-sm wrap-anywhere">
                {describe()}
            </p>
            {spares && <p className="text-sm text-muted-foreground">Spares: {spares}.</p>}
            {whose.theirs && <p className="text-sm text-muted-foreground">Only from their sealed and open bottles.</p>}
        </section>
    );
}
