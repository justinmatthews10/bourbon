import { ClearFiltersLink } from '@/components/filter-controls';
import { NO_FILTERS, stashAddress, type Asked } from '@/lib/stash';

export function ClearFilters({ asked, label, className }: { asked: Asked; label: string; className?: string }) {
    return (
        <ClearFiltersLink href={stashAddress({ ...asked, filters: NO_FILTERS })} label={label} className={className} />
    );
}
