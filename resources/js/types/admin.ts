import type { Availability, PriceRange, Release, Style } from '@/types';

export type Status = 'draft' | 'approved' | 'rejected';

export interface Origin {
    kind: 'person' | 'draft_file' | 'deleted_account' | 'unknown';
    /** The person's name or the file's. */
    name?: string;
}

export interface Summary {
    id: number;
    /** Changes with every save. Sent back with a form, so an old tab can't undo newer work. */
    version: string;
    status: Status;
    name: string;
    brand: string;
    distillery_name: string;
    proof: string;
    age_years: number | null;
}

export interface EntryRelease extends Release {
    /** Someone's bottle or rating points at it, so it can't be removed. */
    in_use: boolean;
}

export interface Entry extends Summary {
    styles: Style[];
    corn_percent: number | null;
    rye_percent: number | null;
    wheat_percent: number | null;
    barley_percent: number | null;
    price_range: PriceRange | null;
    availability: Availability | null;
    description: string | null;
    aliases: string[];
    releases: EntryRelease[];
}
