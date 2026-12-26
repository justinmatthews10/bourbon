import type { Origin, ReleaseKind, Summary } from '@/types/admin';

export const releaseKinds: Record<ReleaseKind, string> = {
    batch: 'Batch',
    year: 'Year',
    pick: 'Store or barrel pick',
};

export function describeOrigin({ kind, name }: Origin) {
    if (kind === 'person') return `Suggested by ${name}`;
    if (kind === 'draft_file') return `From the draft file ${name}`;
    if (kind === 'deleted_account') return 'Suggested by someone whose account is deleted';

    return 'No record of where it came from';
}

export function describeAge(years: number | null) {
    if (years === null) return 'no age statement';

    return years === 1 ? '1 year old' : `${years} years old`;
}

export const describeStrength = ({ proof, age_years: age }: Summary) => `${proof} proof, ${describeAge(age)}`;
