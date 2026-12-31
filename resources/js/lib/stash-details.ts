import { router } from '@inertiajs/react';
import { useCallback, useEffect, useState } from 'react';

import type { StashBourbon } from '@/lib/stash';

/** Where focus goes back to when the details close. */
export const slotId = (bourbon: number) => `slot-${bourbon}`;

/**
 * Which bourbon the details are about. Pointing at one or moving focus to it previews it. A click or Enter keeps it: then
 * nothing else replaces it, so the pointer can pass other bourbons on its way to the buttons in the details.
 *
 * `elsewhere` is only for a friend's stash, where the details stay through another page, order or chip. It's the bourbon
 * in the details when the list doesn't have it, fresh from the server, so nothing stays that the friend stopped sharing.
 */
export function useStashDetails(bourbons: StashBourbon[], elsewhere?: StashBourbon | null) {
    const [keptId, setKept] = useState<number | null>(null);
    const [previewedId, setPreviewed] = useState<number | null>(null);
    // By id: after a change it's the new version, and one that left this tab is gone.
    const find = (id: number | null) =>
        [...bourbons, elsewhere].find((bourbon) => bourbon && bourbon.id === id) ?? null;
    const kept = find(keptId);
    const shown = kept ?? find(previewedId);
    const shownId = shown?.id;
    // Gone from this list. Undo can bring it back, but that shouldn't open anything.
    if (keptId !== null && !kept) setKept(null);

    const preview = (id: number | null) => {
        if (!kept) setPreviewed(id);
    };
    const keep = (id: number) => {
        setKept(id);
        setPreviewed(null);
    };
    const close = useCallback(() => {
        setKept(null);
        setPreviewed(null);
    }, []);
    /** The pointer is still on it, so it's a preview again. */
    const letGo = (id: number) => {
        setKept(null);
        setPreviewed(id);
    };

    const stays = elsewhere !== undefined;
    useEffect(() => {
        if (!stays || shownId === undefined) return;

        return router.on('before', ({ detail: { visit } }) => {
            // As in src/http/handlers/friend_stash.rs.
            visit.headers['X-In-Details'] = String(shownId);
        });
    }, [stays, shownId]);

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

    return { kept, shown, preview, keep, letGo, close };
}

export type StashDetails = ReturnType<typeof useStashDetails>;
