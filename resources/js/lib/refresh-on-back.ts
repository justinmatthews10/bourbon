import type { Page, SharedPageProps } from '@inertiajs/core';
import { router } from '@inertiajs/react';

/** When the server answered the last change, or `Infinity` while that isn't known. Every tab of the browser shares it. */
const CHANGED_AT = 'changedAt';

const changedAt = () => Number(localStorage.getItem(CHANGED_AT) ?? 0);

const personOn = ({ props }: Page<Partial<SharedPageProps>>) => props.auth?.user?.id;

/**
 * Back shows a page as it was saved, which is quick, but wrong once something changed. So a page from before the last
 * change is shown at once and then asked for again. Times are the server's, because a phone's clock can be off.
 */
export function refreshOnBack() {
    let stopRefreshing = () => {};
    /** Whether they did anything on the page since Back. Then nothing on it may start afresh. */
    let busy = false;
    for (const kind of ['pointerdown', 'keydown', 'input']) {
        document.addEventListener(kind, () => (busy = true), { capture: true, passive: true });
    }

    router.on('start', ({ detail: { visit } }) => {
        // Its answer could be older than what this visit brings.
        stopRefreshing();
        if (visit.method !== 'get') localStorage.setItem(CHANGED_AT, 'Infinity');
    });
    router.on('beforeUpdate', ({ detail: { page } }) => {
        if (changedAt() === Infinity) localStorage.setItem(CHANGED_AT, String(page.props.made_at));
    });
    router.on('navigate', ({ detail: { page, type } }) => {
        if (type !== 'history' || page.props.made_at >= changedAt()) return;
        // The "Add bottle" form stays as it was sent, so the server notices when it's sent again.
        if ('shown_newest' in page.props) return;
        const person = personOn(page);
        let cancel = () => {};
        busy = false;
        router.get(
            window.location.href,
            {},
            {
                async: true,
                showProgress: false,
                replace: true,
                preserveScroll: true,
                // What one person typed is never kept on another's page.
                preserveState: (next) => busy && personOn(next as Page<SharedPageProps>) === person,
                onCancelToken: (token) => (cancel = token.cancel),
                // Not before: its own start gets here first, and would stop it.
                onStart: () => (stopRefreshing = cancel),
                // The saved page stays: they may be offline, or it's about something that's gone, which they hear when
                // they try to change it.
                onHttpException: () => false,
                onNetworkError: () => false,
            },
        );
    });
}
