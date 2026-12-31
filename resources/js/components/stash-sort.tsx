import { router } from '@inertiajs/react';

import { Label } from '@/components/ui/label';
import { Select } from '@/components/ui/select';
import { MINE, sortNames, stashAddress, type Asked, type Sort, type Whose } from '@/lib/stash';

/** Which go by ratings or bottles. */
const byStash: Sort[] = ['my_rating', 'open_first'];

/** The server keeps the choice in the profile, so it's the same next time and on every device. */
export function StashSort({ asked, sort, whose = MINE }: { asked: Asked; sort: Sort; whose?: Whose }) {
    const offered = (Object.keys(sortNames) as Sort[]).filter((sort) => whose.showsStash || !byStash.includes(sort));

    const names = {
        ...sortNames,
        ...(whose.theirs && { my_rating: 'Their rating' }),
        // The server then goes by the day they were finished.
        ...(asked.tab === 'finished' && { recently_added: 'Recently finished' }),
    };

    function choose(sort: Sort) {
        // With the rest of the address, so the page comes back with the same tab and filters.
        router.put(
            stashAddress({ ...asked, path: `${asked.path}/sort` }),
            { sort },
            { preserveState: true, preserveScroll: true },
        );
    }

    return (
        <div className="flex min-w-0 grow items-center gap-2 sm:grow-0">
            <Label htmlFor="sort" className="sr-only">
                Sort
            </Label>
            <Select
                id="sort"
                value={sort}
                onChange={(event) => choose(event.target.value as Sort)}
                className="max-w-70 min-w-36 grow sm:w-auto"
            >
                {offered.map((value) => (
                    <option key={value} value={value}>
                        {names[value]}
                    </option>
                ))}
            </Select>
        </div>
    );
}
