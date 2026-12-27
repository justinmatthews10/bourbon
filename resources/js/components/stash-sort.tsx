import { router } from '@inertiajs/react';
import { useState } from 'react';

import { Label } from '@/components/ui/label';
import { Select } from '@/components/ui/select';
import { sortNames, stashAddress, type Asked, type Sort } from '@/lib/stash';

/** The server keeps the choice in the profile, so it's the same next time and on every device. */
export function StashSort({ asked, sort }: { asked: Asked; sort: Sort }) {
    /** Until the answer comes back. */
    const [chosen, setChosen] = useState<Sort>();

    function choose(sort: Sort) {
        setChosen(sort);
        // With the rest of the address, so the page comes back with the same tab and filters.
        router.put(
            stashAddress(asked).replace('/shelf', '/shelf/sort'),
            { sort },
            { preserveState: true, preserveScroll: true, onFinish: () => setChosen(undefined) },
        );
    }

    return (
        <div className="flex min-w-0 grow items-center gap-2 sm:grow-0">
            <Label htmlFor="sort">Sort</Label>
            <Select
                id="sort"
                value={chosen ?? sort}
                onChange={(event) => choose(event.target.value as Sort)}
                className="min-w-36 grow sm:w-auto"
            >
                {Object.entries(sortNames).map(([value, name]) => (
                    <option key={value} value={value}>
                        {name}
                    </option>
                ))}
            </Select>
        </div>
    );
}
