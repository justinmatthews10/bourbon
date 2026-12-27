import { getInitialPageFromDOM, type Page, type SharedPageProps } from '@inertiajs/core';
import { http, router } from '@inertiajs/react';

/** Whose page this tab shows. Not `sessionStorage`: that outlives the page, this must not. */
let shownPerson: number | undefined;

function remember(page: Pick<Page<Partial<SharedPageProps>>, 'props'> | null) {
    shownPerson = page?.props.auth?.user?.id ?? shownPerson;
}

/**
 * Tells the server with every request whose page it comes from. If someone else logged in from another tab meanwhile, it
 * refuses to change anything (src/http/middleware/shown_person.rs), so no form has to send this itself.
 */
export function sendShownPerson() {
    remember(getInitialPageFromDOM<Page<SharedPageProps>>('app'));
    router.on('beforeUpdate', (event) => remember(event.detail.page));
    http.onRequest((request) => {
        if (shownPerson !== undefined) {
            request.headers = { ...request.headers, 'X-Shown-Person': String(shownPerson) };
        }
        return request;
    });
}
