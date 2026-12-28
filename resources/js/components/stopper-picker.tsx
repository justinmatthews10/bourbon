import { useState } from 'react';

import { spokenLetter, stopperLetters, type StopperLetter } from '@/lib/stoppers';

interface StopperPickerProps {
    /** Letters of the person's other bottles. */
    has: StopperLetter[];
    chosen?: StopperLetter | null;
    error?: string;
    /** Keeps the choice, but doesn't send it. */
    hidden?: boolean;
}

function describe(letter: StopperLetter | null, before: StopperLetter | null, has: StopperLetter[]) {
    if (!letter) return 'You can add the letter later.';
    if (letter === before) return 'The letter saved for this bottle.';
    if (has.includes(letter)) return 'You have this letter already, so it counts as a spare.';
    const count = has.length + 1;

    return count === stopperLetters.length
        ? 'New letter. That completes the set.'
        : `New letter. That makes ${count} of 8.`;
}

const option =
    'relative grid cursor-pointer place-content-center rounded-md border bg-panel text-center has-checked:border-primary has-focus-visible:ring-[3px] has-focus-visible:ring-ring';

/** Which letter is on a Blanton's stopper. Leaving it out is always fine. */
export function StopperPicker({ has, chosen: before = null, error, hidden = false }: StopperPickerProps) {
    const [chosen, setChosen] = useState<StopperLetter | null>(before);
    const have = (letter: StopperLetter) => letter === before || has.includes(letter);
    const describedBy = [error && 'stopper_letter-error', 'stopper_letter-hint'].filter(Boolean).join(' ');
    const radio = (letter: StopperLetter | null) => ({
        type: 'radio',
        name: 'stopper_letter',
        value: letter ?? '',
        checked: chosen === letter,
        onChange: () => setChosen(letter),
        'aria-invalid': !!error,
        className: 'absolute inset-0 size-full cursor-pointer opacity-0',
    });

    return (
        <fieldset hidden={hidden} disabled={hidden} aria-describedby={describedBy} data-testid="stopper-picker">
            <legend className="text-sm font-medium">Letter on the stopper (optional)</legend>
            <p id="stopper_letter-hint" className="mt-1 text-sm text-muted-foreground">
                It's in a small circle by the horse. The second N has a colon beside it.
            </p>
            <div className="mt-3 grid grid-cols-4 gap-2">
                {stopperLetters.map((letter) => (
                    <label
                        key={letter}
                        className={`${option} min-h-16 has-checked:bg-primary has-checked:text-primary-foreground`}
                    >
                        <input
                            {...radio(letter)}
                            aria-label={`${spokenLetter(letter)}, ${have(letter) ? 'have it' : 'need it'}`}
                        />
                        <span className="font-display text-2xl leading-7 font-medium">{letter}</span>
                        <span className="text-xs">{have(letter) ? 'Have it' : 'Need it'}</span>
                    </label>
                ))}
                {/* Never filled, or it looks like a second Save. */}
                <label
                    className={`${option} col-span-4 min-h-11 text-sm font-medium has-checked:text-primary has-checked:inset-ring has-checked:inset-ring-primary`}
                >
                    <input {...radio(null)} />
                    Not sure yet
                </label>
            </div>
            <p role="status" data-testid="stopper-result" className="mt-2 text-sm">
                {describe(chosen, before, has)}
            </p>
            <p id="stopper_letter-error" aria-live="polite" className="text-sm text-destructive empty:sr-only">
                {error}
            </p>
        </fieldset>
    );
}
