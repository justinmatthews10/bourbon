import { router } from '@inertiajs/react';
import { useEffect, useEffectEvent, useState } from 'react';

import { askedIn, type Asked, type Sort } from '@/lib/stash';

const PAGE = '/shelf';
const SORT = '/shelf/sort';

interface Loading {
    asked: Asked;
    sort?: Sort;
    replace: boolean;
}

/**
 * What the person wants to see by now. While a choice loads, that's ahead of what the page shows. The next choice stops
 * that request, so it has to ask for both: every address on the stash page is built from this.
 */
export function useWanted(shown: Asked, typed: string) {
    const [loading, setLoading] = useState<Loading>();

    const keepSort = useEffectEvent((url: URL) => loading?.sort && url.pathname === PAGE && loading.sort);
    useEffect(() => {
        const stopListening = [
            router.on('before', ({ detail: { visit } }) => {
                const sort = !visit.async && visit.method === 'get' && keepSort(visit.url);
                if (!sort) return;
                // The order isn't in the address, so it's sent again along with the new choice.
                router.visit(SORT + visit.url.search, { ...visit, method: 'put', data: { sort } });

                return false;
            }),
            router.on('start', ({ detail: { visit } }) => {
                if (visit.async || ![PAGE, SORT].includes(visit.url.pathname)) return;
                const { sort } = visit.data as { sort?: Sort };
                setLoading({ asked: askedIn(visit.url), sort, replace: visit.replace });
            }),
            // A request that's stopped finishes before the next one starts. Without an answer, the choice didn't count.
            router.on('finish', ({ detail: { visit } }) => {
                if (!visit.async) setLoading(undefined);
            }),
        ];

        return () => stopListening.forEach((stop) => stop());
    }, []);

    return {
        /** The box is ahead of any request. */
        wanted: { ...(loading?.asked ?? shown), q: typed.trim() },
        sort: loading?.sort,
        /** Whether Back should get a step for a choice that hasn't been answered yet. */
        addsStep: !!loading && !loading.replace,
    };
}
