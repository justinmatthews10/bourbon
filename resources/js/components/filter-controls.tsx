import { Link } from '@inertiajs/react';

import { Button } from '@/components/ui/button';
import { Label } from '@/components/ui/label';
import { Select } from '@/components/ui/select';

export const FILTERS_BUTTON_ID = 'filters-button';

interface FiltersToggleProps {
    /** How many are on. */
    active: number;
    open: boolean;
    onOpen: (open: boolean) => void;
}

/** Opens the panel with the id `filters`. */
export function FiltersToggle({ active, open, onOpen }: FiltersToggleProps) {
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

interface FilterSelectProps<Name extends string, Choice extends string> {
    name: Name;
    label: string;
    chosen: Choice | null;
    choices: Choice[];
    describe: (choice: Choice) => string;
    onChoose: (name: Name, choice: string | null) => void;
}

export function FilterSelect<Name extends string, Choice extends string>(props: FilterSelectProps<Name, Choice>) {
    const { name, label, chosen, choices, describe, onChoose } = props;
    // A bookmark can ask for something that isn't offered any more. The list then still says so.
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

export function ClearFiltersLink({ href, label, className }: { href: string; label: string; className?: string }) {
    return (
        <Link
            href={href}
            preserveState
            preserveScroll
            // The link is gone by then.
            onSuccess={() => document.getElementById(FILTERS_BUTTON_ID)?.focus()}
            className={className}
        >
            {label}
        </Link>
    );
}
