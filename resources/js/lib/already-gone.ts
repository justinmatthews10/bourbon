import { router } from '@inertiajs/react';

import { giveUpForm } from '@/lib/ask-before-leaving';

/** A change to one bottle or tasting. */
const ONE_OF_MINE = /^\/(bottles|tastings)\/\d+/;

/** A page about one friend, or the order of their stash. */
const A_FRIEND = /^\/friends\/\d+(\/(sort|stats|together))?$/;

/** Whether a page is about one friend, so nothing of it may stay once they aren't. */
export const isAboutFriend = (component: string) =>
    ['Friends/Show', 'Friends/Stats', 'Friends/Together'].includes(component);

/**
 * Whoever isn't a friend anymore gets a 404 for that friend's page, the same as for someone who doesn't exist. This goes
 * to Friends, so nothing of the other one stays on the screen. It doesn't say who ended it.
 */
export function leaveFormerFriend() {
    router.get(
        '/friends',
        {},
        {
            replace: window.location.pathname.startsWith('/friends'),
            onSuccess: () => router.flash('no_friend_page', true),
        },
    );
}

/**
 * An old page can still show a bottle or tasting that was removed since. The server answers a change to it with a plain
 * 404, the same as for someone else's, so nothing gives away which one it is. This goes to what's left, and says so.
 */
export function leaveWhatIsGone() {
    let changing = false;
    let ofFriend = false;
    let bourbon: string | undefined;

    router.on('navigate', ({ detail: { page } }) => {
        const { product } = page.props as { product?: { id: number } };
        bourbon = product && `/catalog/${product.id}`;
    });
    router.on('before', ({ detail: { visit } }) => {
        changing = visit.method !== 'get' && ONE_OF_MINE.test(visit.url.pathname);
        // Removing them has its own answer, in `ChangeButton`.
        ofFriend = visit.method !== 'delete' && A_FRIEND.test(visit.url.pathname);
    });
    router.on('httpException', (event) => {
        if (event.detail.response.status !== 404 || !(changing || ofFriend)) return;
        event.preventDefault();
        if (ofFriend) return leaveFormerFriend();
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
