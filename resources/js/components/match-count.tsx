import { ClearFilters } from '@/components/clear-filters';
import { countFilters, describeFilters, meansFinished, MINE, type Asked, type Whose } from '@/lib/stash';
import { cn } from '@/lib/utils';

function describe({ q, filters }: Asked, total: number, theirs: boolean) {
    const matches = total === 0 ? 'Nothing' : total === 1 ? '1 whiskey' : `${total} whiskeys`;
    const where = total === 0 ? (q ? ` in ${theirs ? 'their' : 'your'} stash` : ' here') : '';
    const what = [
        q && ` "${q}"${!theirs && meansFinished(q) && total > 0 ? ', finished bottles included' : ''}`,
        countFilters(filters) > 0 && `: ${describeFilters(filters)}`,
    ];

    return `${matches}${where} ${total > 1 ? 'match' : 'matches'}${what.filter(Boolean).join('')}${total === 0 ? '.' : ''}`;
}

interface MatchCountProps {
    asked: Asked;
    wanted: Asked;
    total: number;
    whose?: Whose;
}

/** How many bourbons a search or filter leaves, and the way out of the filters. */
export function MatchCount({ asked, wanted, total, whose = MINE }: MatchCountProps) {
    const filtered = countFilters(asked.filters) > 0;
    const counts = !!asked.q || filtered;

    return (
        <div className={cn('flex flex-wrap items-center gap-x-3', counts && 'mt-3')}>
            {/* Always there, so a screen reader notices when its words change. */}
            <p role="status" data-testid="match-count" className="text-sm wrap-anywhere text-muted-foreground">
                {counts && describe(asked, total, whose.theirs)}
            </p>
            {filtered && (
                <ClearFilters
                    asked={wanted}
                    label="Clear filters"
                    className="inline-flex min-h-11 items-center text-sm underline"
                />
            )}
        </div>
    );
}
