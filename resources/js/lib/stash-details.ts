import { useCallback, useEffect, useState } from 'react';

import type { StashBourbon } from '@/lib/stash';

/** Where focus goes back to when the details close. */
export const slotId = (bourbon: number) => `slot-${bourbon}`;

/**
 * Which bourbon the details are about. Pointing at one or moving focus to it previews it, a click or Enter keeps it. A
 * preview stays until there's another, so the pointer can move over to the details without losing them.
 */
export function useStashDetails(bourbons: StashBourbon[]) {
    const [keptId, setKept] = useState<number | null>(null);
    const [previewedId, preview] = useState<number | null>(null);
    // By id: after a change it's the new version, and one that left this tab is gone.
    const find = (id: number | null) => bourbons.find((bourbon) => bourbon.id === id) ?? null;
    const kept = find(keptId);
    const shown = find(previewedId) ?? kept;
    const shownId = shown?.id;
    // Gone from this list. Undo can bring it back, but that shouldn't open anything.
    if (keptId !== null && !kept) setKept(null);

    const keep = useCallback((id: number) => {
        setKept(id);
        preview(null);
    }, []);
    const close = useCallback(() => {
        setKept(null);
        preview(null);
    }, []);

    // On the whole page, because what the pointer is on doesn't have focus.
    useEffect(() => {
        if (shownId === undefined) return;
        const onKey = (event: KeyboardEvent) => {
            // An open dialog closes itself.
            if (event.key !== 'Escape' || document.querySelector('dialog[open]')) return;
            const inDetails = document.activeElement?.closest('[data-details]');
            close();
            if (inDetails) document.getElementById(slotId(shownId))?.focus();
        };
        document.addEventListener('keydown', onKey);

        return () => document.removeEventListener('keydown', onKey);
    }, [shownId, close]);

    return { kept, shown, preview, keep, close };
}

export type StashDetails = ReturnType<typeof useStashDetails>;
