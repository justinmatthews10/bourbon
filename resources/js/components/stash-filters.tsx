import { Link, router } from '@inertiajs/react';

import { FiltersToggle, FilterSelect } from '@/components/filter-controls';
import { styleNames } from '@/lib/bourbon';
import { stashTabs, statusNames, tabNames } from '@/lib/shelf';
import {
    countFilters,
    describeRatingChoice,
    MINE,
    stashAddress,
    type Asked,
    type Choices,
    type Filters,
    type Whose,
} from '@/lib/stash';
import { cn } from '@/lib/utils';
import type { StashTab } from '@/types/shelf';

interface StashTabsProps {
    label: string;
    shown: StashTab;
    /** With what's in the search box by now. */
    wanted: Asked;
    /** How many are under each. One that a friend keeps private is `null`, and has no tab. */
    totals: Record<StashTab, number | null>;
    className?: string;
}

export function StashTabs({ label, shown, wanted, totals, className }: StashTabsProps) {
    const tabs = stashTabs.filter((tab) => totals[tab] !== null);
    // Four with their numbers beside them don't fit on a phone.
    const stacked = tabs.length > 3;

    return (
        <nav aria-label={label} className={cn('mt-4 flex border-b', className)}>
            {tabs.map((tab) => (
                <Link
                    key={tab}
                    href={stashAddress({ ...wanted, tab })}
                    aria-current={tab === shown ? 'page' : undefined}
                    className={cn(
                        'flex min-h-11 flex-1 items-center justify-center gap-1 border-b-4 border-transparent px-1 text-sm focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-ring aria-[current]:border-trim aria-[current]:font-medium sm:flex-none sm:px-4 sm:text-base',
                        stacked && 'max-sm:flex-col max-sm:gap-0 max-sm:px-0',
                    )}
                >
                    {tabNames[tab]}{' '}
                    <span className={cn('text-muted-foreground', stacked && 'max-sm:text-xs')}>({totals[tab]})</span>
                </Link>
            ))}
        </nav>
    );
}

export function NoneLeft() {
    return (
        <p data-testid="none-left" className="mt-4 rounded-lg border-2 bg-panel p-6">
            Try fewer filters, or look under another tab.
        </p>
    );
}

const ratingChoices = ({ best_rating: best, unrated }: Choices) => [
    ...['5', '4', '3', '2', '1'].filter((stars) => Number(best) >= Number(stars)),
    ...(unrated ? ['none'] : []),
];

/** In the order of `names`, not of the alphabet. */
const inOrder = <Choice extends string>(names: Record<Choice, string>, offered: Choice[]) =>
    (Object.keys(names) as Choice[]).filter((choice) => offered.includes(choice));

interface FiltersButtonProps {
    asked: Asked;
    open: boolean;
    onOpen: (open: boolean) => void;
}

/** Opens the `FiltersPanel`. */
export function FiltersButton({ asked: { filters }, open, onOpen }: FiltersButtonProps) {
    // The chips of a friend's stash say themselves which one is on.
    const active = countFilters({ ...filters, compare: null });

    return <FiltersToggle active={active} open={open} onOpen={onOpen} />;
}

interface FiltersPanelProps {
    asked: Asked;
    choices: Choices;
    whose?: Whose;
    /** The tabs there are. */
    tabs?: StashTab[];
    open: boolean;
}

/** A choice counts at once. */
export function FiltersPanel({ asked, choices, whose = MINE, tabs = stashTabs, open }: FiltersPanelProps) {
    const { filters, q } = asked;

    const choose = (name: keyof Filters, choice: string | null) =>
        router.get(
            stashAddress({ ...asked, filters: { ...filters, [name]: choice } }),
            {},
            { preserveState: true, preserveScroll: true },
        );

    return (
        <div
            id="filters"
            role="group"
            aria-label="Filters"
            hidden={!open}
            className="mt-3 grid gap-3 rounded-lg border bg-panel p-4 sm:grid-cols-2 [&[hidden]]:hidden"
        >
            {q && tabs.length > 1 && (
                <FilterSelect
                    name="state"
                    label={`In ${whose.theirs ? 'their' : 'my'} stash as`}
                    chosen={filters.state}
                    choices={tabs}
                    describe={(tab) => tabNames[tab as StashTab]}
                    onChoose={choose}
                />
            )}
            <FilterSelect
                name="status"
                label="Has a bottle that's"
                chosen={filters.status}
                choices={inOrder(statusNames, choices.statuses)}
                describe={(status) => statusNames[status as keyof typeof statusNames]}
                onChoose={choose}
            />
            <FilterSelect
                name="style"
                label="Style"
                chosen={filters.style}
                choices={inOrder(styleNames, choices.styles)}
                describe={(style) => styleNames[style as keyof typeof styleNames]}
                onChoose={choose}
            />
            <FilterSelect
                name="distillery"
                label="Distillery"
                chosen={filters.distillery}
                choices={choices.distilleries}
                describe={(distillery) => distillery}
                onChoose={choose}
            />
            <FilterSelect
                name="rating"
                label={`${whose.theirs ? 'Their' : 'My'} latest rating`}
                chosen={filters.rating}
                choices={ratingChoices(choices)}
                describe={describeRatingChoice}
                onChoose={choose}
            />
        </div>
    );
}
