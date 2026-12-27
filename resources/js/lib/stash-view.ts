import { useState } from 'react';

export type StashView = 'grid' | 'list';

const KEY = 'stash-view';

/** A browser can refuse to store anything. The page then starts as a list each time. */
function remembered(): StashView {
    try {
        return window.localStorage.getItem(KEY) === 'grid' ? 'grid' : 'list';
    } catch {
        return 'list';
    }
}

/** Kept on this device only: a phone and a desktop suit different views. */
export function useStashView() {
    const [view, setView] = useState(remembered);

    function choose(view: StashView) {
        setView(view);
        try {
            window.localStorage.setItem(KEY, view);
        } catch {
            // It still changes for now.
        }
    }

    return [view, choose] as const;
}
