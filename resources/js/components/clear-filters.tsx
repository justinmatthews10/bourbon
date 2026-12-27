import { Link } from '@inertiajs/react';

import { FILTERS_BUTTON_ID } from '@/components/stash-filters';
import { NO_FILTERS, stashAddress, type Asked } from '@/lib/stash';

export function ClearFilters({ asked, label, className }: { asked: Asked; label: string; className?: string }) {
    return (
        <Link
            href={stashAddress({ ...asked, filters: NO_FILTERS })}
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
