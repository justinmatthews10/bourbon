import { router } from '@inertiajs/react';

import { Label } from '@/components/ui/label';
import { Select } from '@/components/ui/select';
import { MINE, sortNames, stashAddress, type Asked, type Sort, type Whose } from '@/lib/stash';
import { cn } from '@/lib/utils';

/** Which go by ratings or bottles. */
const byStash: Sort[] = ['my_rating', 'open_first'];

/** The server keeps the choice in the profile, so it's the same next time and on every device. */
export function StashSort({ asked, sort, whose = MINE }: { asked: Asked; sort: Sort; whose?: Whose }) {
    const offered = (Object.keys(sortNames) as Sort[]).filter((sort) => whose.showsStash || !byStash.includes(sort));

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
            <Label htmlFor="sort" className={cn(whose.theirs && 'sr-only')}>
                Sort
            </Label>
            <Select
                id="sort"
                value={sort}
                onChange={(event) => choose(event.target.value as Sort)}
                className={cn('min-w-36 grow sm:w-auto', whose.theirs && 'max-w-70')}
            >
                {offered.map((value) => (
                    <option key={value} value={value}>
                        {whose.theirs && value === 'my_rating' ? 'Their rating' : sortNames[value]}
                    </option>
                ))}
            </Select>
        </div>
    );
}
