import { router } from '@inertiajs/react';
import * as React from 'react';

import { Button } from '@/components/ui/button';
import { Label } from '@/components/ui/label';
import { Select } from '@/components/ui/select';
import { styleNames } from '@/lib/bourbon';
import { stateNames, statusNames } from '@/lib/shelf';
import { countFilters, describeRatingChoice, stashAddress, type Asked, type Choices, type Filters } from '@/lib/stash';

export const FILTERS_BUTTON_ID = 'filters-button';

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

interface StashFiltersProps {
    asked: Asked;
    choices: Choices;
    /** What goes beside the Filters button. */
    children?: React.ReactNode;
    /** What the filters leave. Above what they open, so a choice there shows it on a small screen too. */
    count: React.ReactNode;
}

/** The Filters button, and what it opens. A choice counts at once. */
export function StashFilters({ asked, choices, children, count }: StashFiltersProps) {
    const [open, setOpen] = React.useState(false);
    const { filters, q } = asked;
    const active = countFilters(filters);

    const choose = (name: keyof Filters, choice: string | null) =>
        router.get(
            stashAddress({ ...asked, filters: { ...filters, [name]: choice } }),
            {},
            { preserveState: true, preserveScroll: true },
        );

    return (
        <>
            <div className="mt-4 flex flex-wrap items-center gap-2">
                <Button
                    id={FILTERS_BUTTON_ID}
                    type="button"
                    variant="outline"
                    size="touch"
                    aria-expanded={open}
                    aria-controls="filters"
                    onClick={() => setOpen(!open)}
                >
                    Filters{active > 0 && ` (${active})`}
                </Button>
                {children}
            </div>
            {count}
            <div
                id="filters"
                role="group"
                aria-label="Filters"
                hidden={!open}
                className="mt-3 grid gap-3 rounded-lg border bg-panel p-4 sm:grid-cols-2 [&[hidden]]:hidden"
            >
                {q && (
                    <Filter
                        name="state"
                        label="On my shelf as"
                        chosen={filters.state}
                        choices={Object.keys(stateNames)}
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
                    label="My latest rating"
                    chosen={filters.rating}
                    choices={ratingChoices(choices)}
                    describe={describeRatingChoice}
                    onChoose={choose}
                />
            </div>
        </>
    );
}
