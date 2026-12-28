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
    rye_whiskey: 'Rye whiskey',
    straight_rye: 'Straight rye',
    tennessee: 'Tennessee whiskey',
    wheat_whiskey: 'Wheat whiskey',
    american_single_malt: 'American single malt',
    american_whiskey: 'Other American whiskey',
    scotch_single_malt: 'Scotch single malt',
    scotch_blended: 'Blended Scotch',
    irish: 'Irish whiskey',
    canadian: 'Canadian whisky',
    japanese: 'Japanese whisky',
    world_whisky: 'Whisky from elsewhere',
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
