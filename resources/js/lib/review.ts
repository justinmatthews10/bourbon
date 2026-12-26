import type { Origin, Summary } from '@/types/admin';

export function describeOrigin({ kind, name }: Origin) {
    if (kind === 'person') return `Suggested by ${name}`;
    if (kind === 'draft_file') return `From the draft file ${name}`;
    if (kind === 'deleted_account') return 'Suggested by someone whose account is deleted';

    return 'No record of where it came from';
}

/** For the middle of a sentence. `describeAge` in lib/bourbon is for a list of facts. */
export function ageInSentence(years: number | null) {
    if (years === null) return 'no age statement';

    return years === 1 ? '1 year old' : `${years} years old`;
}

export const describeStrength = ({ proof, age_years: age }: Summary) => `${proof} proof, ${ageInSentence(age)}`;
