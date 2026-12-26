import { cn } from '@/lib/utils';
import type { Availability } from '@/types';

const rarities: Record<Availability, { word: string; pips: number; color: string }> = {
    everyday: { word: 'Common', pips: 1, color: 'text-r-common' },
    wide: { word: 'Uncommon', pips: 2, color: 'text-r-uncommon' },
    limited: { word: 'Rare', pips: 3, color: 'text-r-rare' },
    allocated: { word: 'Epic', pips: 4, color: 'text-r-epic' },
    discontinued: { word: 'Legendary', pips: 5, color: 'text-r-legendary' },
};

export const rarityColor = (availability: Availability) => rarities[availability].color;

/** Always the word and the gems together: the five colors can't all be told apart by everyone. */
export function Rarity({ availability, className }: { availability: Availability; className?: string }) {
    const { word, pips, color } = rarities[availability];

    return (
        <span data-testid="rarity" className={cn('whitespace-nowrap', color, className)}>
            {word} <span aria-hidden="true">{'◆'.repeat(pips)}</span>
        </span>
    );
}
