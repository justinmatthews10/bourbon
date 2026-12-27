import { getInitialPageFromDOM, type Page, type SharedPageProps } from '@inertiajs/core';
import { router } from '@inertiajs/react';

// Kept for the tab, like Inertia's own history key, so it also survives full page loads.
const LAST_PERSON = 'lastPersonId';

function clearIfSomeoneElse(page: Pick<Page<Partial<SharedPageProps>>, 'props'> | null) {
    // Logged-out pages and partial reloads name nobody. The login page and logging out clear the history themselves.
    const id = page?.props.auth?.user?.id;
    if (id === undefined) return;

    const last = sessionStorage.getItem(LAST_PERSON);
    if (last !== null && last !== String(id)) router.clearHistory();
    sessionStorage.setItem(LAST_PERSON, String(id));
}

/**
 * Someone else can log in from another tab. Before this tab shows their first page, it forgets the last person's
 * pages, so Back can't show them. It has to happen before: the new page is then stored under a new key and stays readable.
 * Call it before the app starts, because Inertia reads the history as it starts.
 */
export function forgetOtherPersonsHistory() {
    clearIfSomeoneElse(getInitialPageFromDOM<Page<SharedPageProps>>('app'));
    router.on('beforeUpdate', (event) => clearIfSomeoneElse(event.detail.page));
}
