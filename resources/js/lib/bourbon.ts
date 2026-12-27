import type { Availability, Mashbill, ReleaseKind, Style } from '@/types';

export const styleNames: Record<Style, string> = {
    bourbon: 'Bourbon',
    straight_bourbon: 'Straight bourbon',
    bottled_in_bond: 'Bottled-in-bond',
    wheated: 'Wheated',
    high_rye: 'High-rye',
    small_batch: 'Small batch',
    single_barrel: 'Single barrel',
    cask_strength: 'Cask strength',
};

export const releaseKinds: Record<ReleaseKind, string> = {
    batch: 'Batch',
    year: 'Year',
    pick: 'Store or barrel pick',
};

export const availabilityNames: Record<Availability, string> = {
    everyday: 'Everyday',
    wide: 'Wide',
    limited: 'Limited',
    allocated: 'Allocated',
    discontinued: 'Nearly impossible',
};

export function describeAge(years: number | null) {
    if (years === null) return 'NAS (no age statement)';

    return years === 1 ? '1 year' : `${years} years`;
}

export function describeMashbill(mashbill: Mashbill | null) {
    if (!mashbill) return 'Undisclosed';

    return (['corn', 'rye', 'wheat', 'barley'] as const)
        .filter((grain) => mashbill[grain] > 0)
        .map((grain) => `${mashbill[grain]}% ${grain}`)
        .join(', ');
}
