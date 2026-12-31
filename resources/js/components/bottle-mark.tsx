import { BottleImage } from '@/components/bottle-image';
import { Icon } from '@/components/icon';
import { Pips, rarityColor } from '@/components/rarity';
import { markWords } from '@/lib/friends';
import { cn } from '@/lib/utils';
import type { Mark, MarkedWhiskey } from '@/types/friends';

const icon = (mark: Mark) =>
    mark === 'want' ? ({ name: 'bookmark', filled: true } as const) : { name: 'tick' as const };

/** On the corner of a slot, which is `relative`. For the eyes only: the slot's own name says `markWords` too. */
export function MarkTag({ mark }: { mark: Mark }) {
    return (
        <span
            aria-hidden="true"
            data-testid={`mark-${mark}`}
            className={cn(
                'absolute -top-2 -right-1.5 flex size-5 items-center justify-center rounded-sm text-panel',
                mark === 'want' ? 'bg-gold' : 'bg-muted-foreground',
            )}
        >
            <Icon {...icon(mark)} stroke={2.4} className="size-3.5" />
        </span>
    );
}

/** The same in words, beside a whiskey's name. `children` replaces them: "2 you want". */
export function MarkWords({ mark, children = markWords[mark] }: { mark: Mark; children?: React.ReactNode }) {
    return (
        <span
            className={cn(
                'inline-flex items-center gap-1 text-sm',
                mark === 'want' ? 'font-medium text-gold' : 'text-muted-foreground',
            )}
        >
            <Icon {...icon(mark)} stroke={2.2} className="size-4" />
            {children}
        </span>
    );
}

/** Below a grid with marks. */
export function MarkLegend() {
    return (
        <p data-testid="mark-legend" className="flex flex-wrap gap-x-4 gap-y-1">
            <MarkWords mark="want" />
            <MarkWords mark="own" />
        </p>
    );
}

/** A whiskey as a slot that does nothing by itself, such as on a friend's card. */
export function MarkedSlot({ whiskey: { product, mark } }: { whiskey: MarkedWhiskey }) {
    const { name, availability } = product;

    return (
        <span
            role="img"
            aria-label={[name, mark && markWords[mark]].filter(Boolean).join(', ')}
            data-testid="marked-slot"
            className={cn(
                'relative flex size-[52px] flex-col items-center justify-between rounded-md border-2 border-current bg-slot pt-0.5',
                availability ? rarityColor(availability) : 'text-trim',
            )}
        >
            <BottleImage product={product} small className="h-9 w-10" />
            {availability && (
                <span className="text-[8px] leading-[10px] tracking-[-1px]">
                    <Pips availability={availability} />
                </span>
            )}
            {mark && <MarkTag mark={mark} />}
        </span>
    );
}
