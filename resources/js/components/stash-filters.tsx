import { Link, router } from '@inertiajs/react';
import * as React from 'react';

import { Button } from '@/components/ui/button';
import { Label } from '@/components/ui/label';
import { Select } from '@/components/ui/select';
import { styleNames } from '@/lib/bourbon';
import { shelfStates, stateNames, statusNames } from '@/lib/shelf';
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
import type { ShelfState } from '@/types/shelf';

export const FILTERS_BUTTON_ID = 'filters-button';

interface StashTabsProps {
    label: string;
    shown: ShelfState;
    /** With what's in the search box by now. */
    wanted: Asked;
    /** How many are under each. One that a friend keeps private is `null`, and has no tab. */
    totals: Record<ShelfState, number | null>;
    className?: string;
}

export function StashTabs({ label, shown, wanted, totals, className }: StashTabsProps) {
    return (
        <nav aria-label={label} className={cn('mt-4 flex border-b', className)}>
            {shelfStates.map(
                (state) =>
                    totals[state] !== null && (
                        <Link
                            key={state}
                            href={stashAddress({ ...wanted, tab: state })}
                            aria-current={state === shown ? 'page' : undefined}
                            className="flex min-h-11 flex-1 items-center justify-center gap-1 border-b-4 border-transparent px-1 text-sm focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-ring aria-[current]:border-trim aria-[current]:font-medium sm:flex-none sm:px-4 sm:text-base"
                        >
                            {stateNames[state]} <span className="text-muted-foreground">({totals[state]})</span>
                        </Link>
                    ),
            )}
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

interface FilterProps {
    name: keyof Filters;
    label: string;
    chosen: string | null;
    choices: string[];
    describe: (choice: string) => string;
    onChoose: (name: keyof Filters, choice: string | null) => void;
}

function Filter({ name, label, chosen, choices, describe, onChoose }: FilterProps) {
    // A bookmark can ask for something that isn't on the shelf any more. The list then still says so.
    const all = chosen && !choices.includes(chosen) ? [...choices, chosen] : choices;
    if (all.length === 0) return null;

    return (
        <div className="grid min-w-0 gap-1.5">
            <Label htmlFor={`filter-${name}`}>{label}</Label>
            <Select
                id={`filter-${name}`}
                value={chosen ?? ''}
                onChange={(event) => onChoose(name, event.target.value || null)}
            >
                <option value="">Any</option>
                {all.map((choice) => (
                    <option key={choice} value={choice}>
                        {describe(choice)}
                    </option>
                ))}
            </Select>
        </div>
    );
}

interface FiltersButtonProps {
    asked: Asked;
    open: boolean;
    onOpen: (open: boolean) => void;
}

/** Opens the `FiltersPanel`. */
export function FiltersButton({ asked: { filters }, open, onOpen }: FiltersButtonProps) {
    // The chips of a friend's stash say themselves which one is on.
    const active = countFilters({ ...filters, compare: null });

    return (
        <Button
            id={FILTERS_BUTTON_ID}
            type="button"
            variant="outline"
            size="touch"
            aria-expanded={open}
            aria-controls="filters"
            onClick={() => onOpen(!open)}
        >
            Filters{active > 0 && ` (${active})`}
        </Button>
    );
}

interface FiltersPanelProps {
    asked: Asked;
    choices: Choices;
    whose?: Whose;
    /** The tabs there are. */
    states?: ShelfState[];
    open: boolean;
}

/** A choice counts at once. */
export function FiltersPanel({ asked, choices, whose = MINE, states = shelfStates, open }: FiltersPanelProps) {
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
            {q && states.length > 1 && (
                <Filter
                    name="state"
                    label={`On ${whose.theirs ? 'their' : 'my'} shelf as`}
                    chosen={filters.state}
                    choices={states}
                    describe={(state) => stateNames[state as keyof typeof stateNames]}
                    onChoose={choose}
                />
            )}
            <Filter
                name="status"
                label="Has a bottle that's"
                chosen={filters.status}
                choices={inOrder(statusNames, choices.statuses)}
                describe={(status) => statusNames[status as keyof typeof statusNames]}
                onChoose={choose}
            />
            <Filter
                name="style"
                label="Style"
                chosen={filters.style}
                choices={inOrder(styleNames, choices.styles)}
                describe={(style) => styleNames[style as keyof typeof styleNames]}
                onChoose={choose}
            />
            <Filter
                name="distillery"
                label="Distillery"
                chosen={filters.distillery}
                choices={choices.distilleries}
                describe={(distillery) => distillery}
                onChoose={choose}
            />
            <Filter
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

interface StashFiltersProps {
    asked: Asked;
    choices: Choices;
    /** What goes beside the Filters button. */
    children?: React.ReactNode;
    /** What the filters leave. Above what they open, so a choice there shows it on a small screen too. */
    count: React.ReactNode;
}

/** The Filters button, and what it opens, in the person's own stash. */
export function StashFilters({ asked, choices, children, count }: StashFiltersProps) {
    const [open, setOpen] = React.useState(false);

    return (
        <>
            <div className="mt-4 flex flex-wrap items-center gap-2">
                <FiltersButton asked={asked} open={open} onOpen={setOpen} />
                {children}
            </div>
            {count}
            <FiltersPanel asked={asked} choices={choices} open={open} />
        </>
    );
}
