import type { KeyboardEvent, MouseEvent } from 'react';

import { MarkLegend, MarkTag } from '@/components/bottle-mark';
import { Pips, rarityColor, rarityWord } from '@/components/rarity';
import { DOCKED_ID } from '@/components/stash-details';
import { StashPicture } from '@/components/stash-picture';
import { markWords } from '@/lib/friends';
import { describeFinished, describeShelf } from '@/lib/shelf';
import { MINE, type StashBourbon, type Whose } from '@/lib/stash';
import { slotId, type StashDetails } from '@/lib/stash-details';
import { countStoppers, stopperLetters, type Stoppers } from '@/lib/stoppers';
import { cn } from '@/lib/utils';
import { useWide } from '@/lib/wide';

const FEWEST_SLOTS = 15;

function moveFocus(event: KeyboardEvent<HTMLUListElement>) {
    const slots = [...event.currentTarget.querySelectorAll('button')];
    const now = slots.indexOf(document.activeElement as HTMLButtonElement);
    const columns = window.getComputedStyle(event.currentTarget).gridTemplateColumns.split(' ').length;
    const next = {
        ArrowRight: now + 1,
        ArrowLeft: now - 1,
        ArrowDown: now + columns,
        ArrowUp: now - columns,
        Home: 0,
        End: slots.length - 1,
    }[event.key];
    if (now < 0 || next === undefined) return;
    event.preventDefault();
    slots[next]?.focus();
}

interface SlotProps {
    bourbon: StashBourbon;
    stoppers: Stoppers;
    details: StashDetails;
    onFinished: boolean;
    whose: Whose;
}

function Slot({ bourbon, stoppers, details, onFinished, whose }: SlotProps) {
    const wide = useWide();
    const { id, name, availability, state } = bourbon;
    const stopperCount = bourbon.has_stopper_letter && countStoppers(stoppers);
    const kept = details.kept?.id === id;
    const mark = bourbon.mine?.mark;

    function press(event: MouseEvent) {
        if (kept) return details.letGo(id);
        details.keep(id);
        // Pressed with a key or by a screen reader, not clicked: go on to what it opened.
        if (wide && event.detail === 0) window.requestAnimationFrame(() => document.getElementById(DOCKED_ID)?.focus());
    }

    return (
        <button
            id={slotId(id)}
            type="button"
            data-testid="slot"
            aria-label={[
                name,
                availability && rarityWord(availability),
                onFinished ? describeFinished(bourbon) : describeShelf(state, bourbon, false, whose.theirs),
                stopperCount && `stoppers ${stopperCount}`,
                mark && markWords[mark],
            ]
                .filter(Boolean)
                .join(', ')}
            {...(wide ? { 'aria-pressed': kept } : { 'aria-haspopup': 'dialog' })}
            onClick={press}
            onPointerEnter={() => details.preview(id)}
            onFocus={() => details.preview(id)}
            className={cn(
                'relative flex size-[52px] flex-col items-center justify-between rounded-md border-2 border-current bg-slot pt-0.5 outline-none focus-visible:ring-[3px] focus-visible:ring-ring aria-pressed:ring-[3px] aria-pressed:ring-primary',
                availability ? rarityColor(availability) : 'text-trim',
            )}
        >
            <StashPicture bourbon={bourbon} empty={onFinished} className="h-9 w-10" />
            {availability && (
                <span className="text-[8px] leading-[10px] tracking-[-1px]">
                    <Pips availability={availability} />
                </span>
            )}
            {stopperCount && (
                <span
                    aria-hidden="true"
                    data-testid="stopper-tag"
                    className={cn(
                        'absolute -top-2 rounded-sm bg-gold px-1 text-[11px] leading-[18px] font-medium text-panel',
                        mark ? '-left-1' : '-right-1',
                    )}
                >
                    {stoppers?.length}/{stopperLetters.length}
                </span>
            )}
            {mark && <MarkTag mark={mark} />}
        </button>
    );
}

interface StashGridProps {
    bourbons: StashBourbon[];
    stoppers: Stoppers;
    details: StashDetails;
    /** On the Finished tab: drawn as empty glass. */
    onFinished?: boolean;
    whose?: Whose;
}

/** One tab as slots. The border and gems show the rarity, the details say it in words. */
export function StashGrid({ bourbons, stoppers, details, onFinished = false, whose = MINE }: StashGridProps) {
    return (
        <div className={cn('rounded-lg border-2 bg-panel p-2.5 min-[360px]:p-3', whose.theirs ? 'mt-3' : 'mt-4')}>
            <ul
                data-testid="stash-grid"
                onKeyDown={moveFocus}
                className="grid grid-cols-[repeat(5,52px)] justify-between gap-y-2.5 sm:grid-cols-[repeat(8,52px)] lg:grid-cols-[repeat(auto-fill,52px)] lg:justify-start lg:gap-2.5"
            >
                {bourbons.map((bourbon) => (
                    <li key={bourbon.id}>
                        <Slot
                            bourbon={bourbon}
                            stoppers={stoppers}
                            details={details}
                            onFinished={onFinished}
                            whose={whose}
                        />
                    </li>
                ))}
                {Array.from({ length: Math.max(0, FEWEST_SLOTS - bourbons.length) }, (_, index) => (
                    <li key={`empty-${index}`} aria-hidden="true" className="size-[52px] rounded-md bg-slot" />
                ))}
            </ul>
            {whose.theirs ? (
                <div className="mt-3 grid gap-1.5">
                    {!whose.preview && <MarkLegend />}
                    <p className="text-sm text-muted-foreground">◆ to ◆◆◆◆◆ is how hard a bottle is to find.</p>
                </div>
            ) : (
                <p className="mt-3 text-sm text-muted-foreground">
                    The border and gems show how hard a bottle is to find, from ◆ Common to ◆◆◆◆◆ Legendary. Never its
                    price.
                </p>
            )}
        </div>
    );
}
