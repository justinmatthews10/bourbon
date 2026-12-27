import { useSyncExternalStore } from 'react';

/** Tailwind's `lg`: from here on there's a sidebar, and room for details beside the stash. */
const wide = () => window.matchMedia('(width >= 64rem)');

function subscribe(onChange: () => void) {
    const query = wide();
    query.addEventListener('change', onChange);

    return () => query.removeEventListener('change', onChange);
}

export const useWide = () =>
    useSyncExternalStore(
        subscribe,
        () => wide().matches,
        () => false,
    );
