import { router } from '@inertiajs/react';

import { giveUpForm } from '@/lib/ask-before-leaving';

/** A change to one bottle or tasting. */
const ONE_OF_MINE = /^\/(bottles|tastings)\/\d+/;

/**
 * An old page can still show a bottle or tasting that was removed since. The server answers a change to it with a plain
 * 404, the same as for someone else's, so nothing gives away which one it is. This goes to what's left, and says so.
 */
export function leaveWhatIsGone() {
    let changing = false;
    let bourbon: string | undefined;

    router.on('navigate', ({ detail: { page } }) => {
        const { product } = page.props as { product?: { id: number } };
        bourbon = product && `/catalog/${product.id}`;
    });
    router.on('before', ({ detail: { visit } }) => {
        changing = visit.method !== 'get' && ONE_OF_MINE.test(visit.url.pathname);
    });
    router.on('httpException', (event) => {
        if (!changing || event.detail.response.status !== 404) return;
        event.preventDefault();
        const here = window.location.pathname + window.location.search;
        const staying = !bourbon || window.location.pathname === bourbon;
        giveUpForm();
        router.get(
            staying ? here : bourbon!,
            {},
            {
                replace: staying,
                preserveScroll: staying,
                onSuccess: () => router.flash('gone', true),
            },
        );
    });
}
