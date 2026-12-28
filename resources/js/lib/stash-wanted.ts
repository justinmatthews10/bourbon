import { router, usePage } from '@inertiajs/react';
import { useEffect, useEffectEvent, useState } from 'react';

import { askedIn, stashAddress, type Asked, type Sort } from '@/lib/stash';

interface Loading {
    asked: Asked;
    sort?: Sort;
    replace: boolean;
}

/**
 * What the person wants to see by now. While a choice loads, that's ahead of what the page shows. The next choice stops
 * that request, so it has to ask for both: every address on the stash page is built from this. A change to a bottle
 * stops it too, and comes back with the page as it was. What's still wanted is then asked for after it.
 */
export function useWanted(shown: Asked, typed: string) {
    const { props, flash } = usePage();
    const { path } = shown;
    const [loading, setLoading] = useState<Loading>();
    /** The box is ahead of any request. */
    const wanted = { ...(loading?.asked ?? shown), q: typed.trim() };
    /** Whether Back should get a step for a choice that hasn't been answered yet. */
    const addsStep = !!loading && !loading.replace;

    const keepSort = useEffectEvent((url: URL) => loading?.sort && url.pathname === path && loading.sort);
    const askAgain = useEffectEvent(() => {
        const address = stashAddress(wanted);
        if (!loading?.sort && address === stashAddress(shown)) return setLoading(undefined);
        router.get(
            address,
            {},
            {
                replace: !addsStep,
                preserveState: true,
                preserveScroll: true,
                // What came of the change, with its Undo, is still news.
                onBeforeUpdate: (next) => {
                    next.props.status = props.status;
                    next.flash = flash;
                },
            },
        );
    });
    useEffect(() => {
        const sortPath = `${path}/sort`;
        const isChoice = ({ pathname }: URL) => pathname === path || pathname === sortPath;
        let answered = false;
        const stopListening = [
            router.on('before', ({ detail: { visit } }) => {
                const sort = !visit.async && visit.method === 'get' && keepSort(visit.url);
                if (!sort) return;
                // The order isn't in the address, so it's sent again along with the new choice.
                router.visit(sortPath + visit.url.search, { ...visit, method: 'put', data: { sort } });

                return false;
            }),
            router.on('start', ({ detail: { visit } }) => {
                if (visit.async) return;
                answered = false;
                if (!isChoice(visit.url)) return;
                const { sort } = visit.data as { sort?: Sort };
                setLoading({ asked: askedIn(visit.url), sort, replace: visit.replace });
            }),
            router.on('success', () => void (answered = true)),
            router.on('error', () => void (answered = true)),
            // A request that's stopped finishes before the next one starts. Without an answer, the choice didn't count.
            router.on('finish', ({ detail: { visit } }) => {
                if (visit.async) return;
                if (isChoice(visit.url)) {
                    if (!visit.interrupted) setLoading(undefined);
                } else if (answered) askAgain();
                else setLoading(undefined);
            }),
        ];

        return () => stopListening.forEach((stop) => stop());
    }, [path]);

    return { wanted, sort: loading?.sort, addsStep };
}
