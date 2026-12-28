import type { BottleStatus } from '@/types/shelf';

/** In the order of the name. The second N has a colon on the stopper too. */
export const stopperLetters = ['B', 'L', 'A', 'N', 'T', 'O', 'N:', 'S'] as const;

export type StopperLetter = (typeof stopperLetters)[number];

/** One letter of someone's set. */
export interface Stopper {
    letter: StopperLetter;
    whiskey: string;
    status: BottleStatus;
    spares: number;
}

/** `null` when there's nothing to show it with, or when a friend keeps their stash private. */
export type Stoppers = Stopper[] | null;

export const spokenLetter = (letter: StopperLetter) => (letter === 'N:' ? 'second N' : letter);

const listed = new Intl.ListFormat('en-GB', { type: 'conjunction' });

/** "A, second N and S". Empty when the set is complete. */
export function missingLetters(stoppers: Stopper[]) {
    const missing = stopperLetters.filter((letter) => !stoppers.some((stopper) => stopper.letter === letter));

    return listed.format(missing.map(spokenLetter));
}

/** "O, 2 of T". Empty without any. */
export const spareLetters = (stoppers: Stopper[]) =>
    listed.format(
        stopperLetters.flatMap((letter) => {
            const spares = stoppers.find((stopper) => stopper.letter === letter)?.spares ?? 0;
            if (spares === 0) return [];

            return [spares === 1 ? spokenLetter(letter) : `${spares} of ${spokenLetter(letter)}`];
        }),
    );

/** "5 of 8". Nothing before the first letter. */
export const countStoppers = (stoppers: Stoppers) =>
    stoppers && stoppers.length > 0 ? `${stoppers.length} of ${stopperLetters.length}` : undefined;
