import { Link } from '@inertiajs/react';

import { FILTERS_BUTTON_ID } from '@/components/stash-filters';
import { countFilters, describeFilters, meansFinished, NO_FILTERS, stashAddress, type Asked } from '@/lib/stash';
import { cn } from '@/lib/utils';

function describe({ q, filters }: Asked, total: number) {
    const matches = total === 0 ? 'Nothing' : total === 1 ? '1 bourbon' : `${total} bourbons`;
    const where = total === 0 ? (q ? ' on your shelf' : ' here') : '';
    const what = [
        q && ` "${q}"${meansFinished(q) && total > 0 ? ', finished bottles included' : ''}`,
        countFilters(filters) > 0 && `: ${describeFilters(filters)}`,
    ];

    return `${matches}${where} ${total > 1 ? 'match' : 'matches'}${what.filter(Boolean).join('')}${total === 0 ? '.' : ''}`;
}

/** How many bourbons a search or filter leaves, and the way out of the filters. */
export function MatchCount({ asked, total }: { asked: Asked; total: number }) {
    const filtered = countFilters(asked.filters) > 0;
    const counts = !!asked.q || filtered;

    return (
        <div className={cn('flex flex-wrap items-center gap-x-3', counts && 'mt-3')}>
            {/* Always there, so a screen reader notices when its words change. */}
            <p role="status" data-testid="match-count" className="text-sm wrap-anywhere text-muted-foreground">
                {counts && describe(asked, total)}
            </p>
            {filtered && (
                <Link
                    href={stashAddress({ ...asked, filters: NO_FILTERS })}
                    preserveState
                    preserveScroll
                    // The link is gone by then.
                    onSuccess={() => document.getElementById(FILTERS_BUTTON_ID)?.focus()}
                    className="inline-flex min-h-11 items-center text-sm underline"
                >
                    Clear filters
                </Link>
            )}
        </div>
    );
}
