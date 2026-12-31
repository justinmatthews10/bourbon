import { router } from '@inertiajs/react';
import { useState, type ReactNode } from 'react';

import { ClearFiltersLink, FilterSelect, FiltersToggle } from '@/components/filter-controls';
import { availabilities, rarityWord } from '@/components/rarity';
import { Label } from '@/components/ui/label';
import { Select } from '@/components/ui/select';
import { styleNames } from '@/lib/bourbon';
import {
    catalogAddress,
    countFilters,
    kindNames,
    NO_FILTERS,
    offeredStyles,
    onShelfNames,
    priceNames,
    proofNames,
    sortNames,
    type Asked,
    type Filters,
    type Sort,
} from '@/lib/catalog';
import type { Availability, PriceRange, Style } from '@/types';

const show = (asked: Asked) => router.get(catalogAddress(asked), {}, { preserveState: true, preserveScroll: true });

function SortMenu({ asked }: { asked: Asked }) {
    // What there is without a choice has no value of its own, so the address stays short.
    const { name, ...others } = sortNames;
    const offered = asked.q ? { '': 'Best match', name, ...others } : { '': name, ...others };
    const chosen = !asked.q && asked.sort === 'name' ? '' : (asked.sort ?? '');

    return (
        <div className="flex min-w-0 grow items-center gap-2 sm:grow-0">
            <Label htmlFor="sort">Sort</Label>
            <Select
                id="sort"
                value={chosen}
                onChange={(event) => show({ ...asked, sort: (event.target.value || null) as Sort | null })}
                className="min-w-36 grow sm:w-auto"
            >
                {Object.entries(offered).map(([value, label]) => (
                    <option key={value} value={value}>
                        {label}
                    </option>
                ))}
            </Select>
        </div>
    );
}

/** A choice counts at once. */
function FiltersPanel({ asked, open }: { asked: Asked; open: boolean }) {
    const { filters } = asked;
    const onChoose = (name: keyof Filters, choice: string | null) =>
        show({ ...asked, filters: { ...filters, [name]: choice } });

    return (
        <div
            id="filters"
            role="group"
            aria-label="Filters"
            hidden={!open}
            className="mt-3 grid gap-3 rounded-lg border bg-panel p-4 sm:grid-cols-2 [&[hidden]]:hidden"
        >
            <FilterSelect
                name="kind"
                label="Type"
                chosen={filters.kind}
                choices={Object.keys(kindNames)}
                describe={(kind) => kindNames[kind as keyof typeof kindNames]}
                onChoose={onChoose}
            />
            <FilterSelect
                name="style"
                label="Style"
                chosen={filters.style}
                choices={offeredStyles}
                describe={(style) => styleNames[style as Style]}
                onChoose={onChoose}
            />
            <FilterSelect
                name="rarity"
                label="Rarity"
                chosen={filters.rarity}
                choices={availabilities}
                describe={(rarity) => rarityWord(rarity as Availability)}
                onChoose={onChoose}
            />
            <FilterSelect
                name="price"
                label="Price"
                chosen={filters.price}
                choices={Object.keys(priceNames)}
                describe={(price) => priceNames[price as PriceRange]}
                onChoose={onChoose}
            />
            <FilterSelect
                name="proof"
                label="Proof"
                chosen={filters.proof}
                // Not `Object.keys`: that puts the numbers first.
                choices={['under_90', '90', '100', '110', '120']}
                describe={(proof) => proofNames[proof as keyof typeof proofNames]}
                onChoose={onChoose}
            />
            <FilterSelect
                name="on_shelf"
                label="My stash"
                chosen={filters.on_shelf}
                choices={Object.keys(onShelfNames)}
                describe={(onShelf) => onShelfNames[onShelf as keyof typeof onShelfNames]}
                onChoose={onChoose}
            />
        </div>
    );
}

interface CatalogControlsProps {
    /** With what's in the search box and what's still loading. */
    wanted: Asked;
    /** Whether the list on the page has filters on. */
    filtered: boolean;
    /** What the filters leave. Above what they open, so a choice there shows it on a small screen too. */
    count: ReactNode;
}

/** The filters and the order of the catalog. */
export function CatalogControls({ wanted, filtered, count }: CatalogControlsProps) {
    const [open, setOpen] = useState(false);

    return (
        <>
            <div className="mt-3 flex flex-wrap items-center gap-2">
                <FiltersToggle active={countFilters(wanted.filters)} open={open} onOpen={setOpen} />
                <SortMenu asked={wanted} />
            </div>
            <div className="mt-3 flex flex-wrap items-center gap-x-3">
                {count}
                {filtered && (
                    <ClearFiltersLink
                        href={catalogAddress({ ...wanted, filters: NO_FILTERS })}
                        label="Clear filters"
                        className="inline-flex min-h-11 items-center text-sm underline"
                    />
                )}
            </div>
            <FiltersPanel asked={wanted} open={open} />
        </>
    );
}
