import '../css/app.css';
import { createInertiaApp, router } from '@inertiajs/react';

import { leaveWhatIsGone } from '@/lib/already-gone';
import { askBeforeLeaving } from '@/lib/ask-before-leaving';
import { forgetOtherPersonsHistory } from '@/lib/other-persons-history';
import { refreshOnBack } from '@/lib/refresh-on-back';
import { sendShownPerson } from '@/lib/shown-person';
import { tellTimeZone } from '@/lib/time-zone';

if (typeof document !== 'undefined') {
    askBeforeLeaving();
    forgetOtherPersonsHistory();
    sendShownPerson();
    tellTimeZone();
    leaveWhatIsGone();
    refreshOnBack();
}

void createInertiaApp({
    serverHead: true,
    // The security policy only allows styles that carry this page's nonce, Inertia's loading bar included.
    defaults: {
        nonce:
            typeof document === 'undefined'
                ? undefined
                : document.querySelector<HTMLScriptElement>('script[nonce]')?.nonce,
    },
    progress: {
        color: 'var(--gold-text)',
    },
});

if (import.meta.env.DEV && typeof document !== 'undefined') {
    document.addEventListener('laravel:restarted', (event) => {
        event.preventDefault();
        router.reload();
    });
}
