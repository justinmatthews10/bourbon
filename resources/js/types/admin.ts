export type Status = 'draft' | 'approved' | 'rejected';

export type ReleaseKind = 'batch' | 'year' | 'pick';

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

export interface Release {
    id: number;
    kind: ReleaseKind;
    label: string;
    proof: string | null;
    availability: string | null;
}

export interface Entry extends Summary {
    styles: string[];
    corn_percent: number | null;
    rye_percent: number | null;
    wheat_percent: number | null;
    barley_percent: number | null;
    price_range: string | null;
    availability: string | null;
    description: string | null;
    aliases: string[];
    releases: Release[];
}
