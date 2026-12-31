import { count } from '@/lib/count';

const inWords = new Intl.ListFormat('en-US');

/** Above this many, their names would take more than a line. */
const MOST_NAMES = 3;

/**
 * "Your most common style is Wheated, with 4 bottles." `kind` says it for one, for more, and for too many to name:
 * `['most common style', 'most common styles', 'styles']`. The most bottles come first in `bars`. `tied` is how many share
 * the first place, if `bars` can leave some of them out.
 */
export function describeMost(
    [one, more, all]: [string, string, string],
    bars: { name: string; bottles: number }[],
    tied?: number,
) {
    const most = Math.max(...bars.map(({ bottles }) => bottles));
    const names = bars.filter(({ bottles }) => bottles === most).map(({ name }) => name);
    const number = count(most, 'bottle');
    const total = tied ?? names.length;
    if (total === 1) return `Your ${one} is ${names[0]}, with ${number}.`;
    if (total > MOST_NAMES) return `${total} ${all} are tied for the most, with ${number} each.`;

    return `Your ${more} are ${inWords.format(names)}, with ${number} each.`;
}
