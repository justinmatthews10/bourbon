import type { Release } from '@/types';

export type FlavorFamily = 'sweet' | 'fruit' | 'spice' | 'wood' | 'grain' | 'other';

export interface FlavorTag {
    id: number;
    name: string;
    family: FlavorFamily;
}

/** One time the person rated a bourbon. */
export interface Tasting {
    id: number;
    /** Sent back with a change, so an old page can't undo a newer one. */
    version: string;
    /** `0.5` to `5`, in halves. */
    stars: string;
    tasted_on: string;
    release: { id: number; label: string } | null;
    nose: string | null;
    palate: string | null;
    finish: string | null;
    flavor_tags: FlavorTag[];
}

/** The person's own tastings of one bourbon, newest first, one page at a time. */
export interface TastingHistory {
    latest: string | null;
    average: string | null;
    total: number;
    newest_id: number;
    items: Tasting[];
    page: number;
    last_page: number;
    flavor_tags: FlavorTag[];
}

export type ReleaseChoice = Pick<Release, 'id' | 'kind' | 'label'>;
