import { router } from '@inertiajs/react';
import { useState, type ReactNode } from 'react';

import { Icon } from '@/components/icon';
import { SearchBox } from '@/components/search-box';
import { FiltersButton, FiltersPanel, StashTabs } from '@/components/stash-filters';
import { firstNamePossessive } from '@/lib/friends';
import { overlapNames, stashAddress, type Asked, type Chips, type Choices, type Whose } from '@/lib/stash';
import type { Overlap } from '@/types/friends';
import type { ShelfState } from '@/types/shelf';

const overlaps = Object.keys(overlapNames) as Overlap[];

/** One at a time, because no whiskey is in two of them. Another tap on the one that's on turns it off. */
function CompareChips({ asked, chips }: { asked: Asked; chips: Chips }) {
    const { filters } = asked;
    const choose = (compare: Overlap | null) =>
        router.get(
            stashAddress({ ...asked, filters: { ...filters, compare } }),
            {},
            { preserveState: true, preserveScroll: true },
        );

    return (
        <div role="group" aria-label="What it is to you" className="flex flex-wrap gap-[7px]">
            {overlaps.map(
                (overlap) =>
                    chips[overlap] !== null && (
                        <button
                            key={overlap}
                            type="button"
                            data-testid={`chip-${overlap}`}
                            aria-pressed={filters.compare === overlap}
                            onClick={() => choose(filters.compare === overlap ? null : overlap)}
                            className="inline-flex h-11 items-center gap-1 rounded-full border bg-panel px-2 text-sm whitespace-nowrap outline-none focus-visible:ring-[3px] focus-visible:ring-ring aria-pressed:bg-primary aria-pressed:text-primary-foreground"
                        >
                            {overlap === 'want' && <Icon name="bookmark" filled stroke={2.4} className="size-3.5" />}
                            {overlap === 'both' && <Icon name="tick" stroke={2.4} className="size-3.5" />}
                            {overlapNames[overlap]} <span className="font-medium">{chips[overlap]}</span>
                        </button>
                    ),
            )}
        </div>
    );
}

interface StashControlsProps {
    /** What the page shows. */
    shown: ShelfState;
    q: string;
    /** With what's in the search box by now. */
    wanted: Asked;
    whose: Whose;
    choices: Choices;
    chips?: Chips;
    totals: Record<ShelfState, number | null>;
    /** The tabs there are. */
    states: ShelfState[];
    onType: (text: string) => void;
    addsStep: boolean;
    /** Whether there's something in the list, or could be with other filters. */
    canFilter: boolean;
    /** The order and the view. */
    children?: ReactNode;
    count: ReactNode;
}

/** Everything above the bottles, in as little room as it takes. */
export function StashControls(props: StashControlsProps) {
    const { shown, q, wanted, whose, choices, chips, totals, states, onType, addsStep, canFilter, children, count } =
        props;
    const [open, setOpen] = useState(false);
    const owner = whose.theirs ? firstNamePossessive(whose.name) : 'your';
    const canCompare = canFilter && !!chips && overlaps.some((overlap) => chips[overlap] !== null);

    return (
        <>
            {states.some((state) => totals[state] !== 0) && (
                <div className="mt-3 flex items-start gap-2">
                    <div className="min-w-0 flex-1">
                        <SearchBox
                            label={`Search ${owner} stash`}
                            compact
                            q={q}
                            address={(q) => stashAddress({ ...wanted, q })}
                            onType={onType}
                            addsStep={addsStep}
                        />
                    </div>
                    {canFilter && <FiltersButton asked={wanted} open={open} onOpen={setOpen} />}
                </div>
            )}
            {!q && states.length > 1 && (
                <StashTabs
                    label={whose.theirs ? `${owner} stash` : 'Your stash'}
                    shown={shown}
                    wanted={wanted}
                    totals={totals}
                    className="mt-1"
                />
            )}
            {canFilter && (
                <>
                    {(canCompare || children) && (
                        <div className="mt-2 flex flex-wrap items-center gap-2">
                            {canCompare && <CompareChips asked={wanted} chips={chips} />}
                            {children && (
                                <div className="flex min-w-0 grow items-center justify-end gap-2">{children}</div>
                            )}
                        </div>
                    )}
                    {count}
                    <FiltersPanel asked={wanted} choices={choices} whose={whose} states={states} open={open} />
                </>
            )}
        </>
    );
}
