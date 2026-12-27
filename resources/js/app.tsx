import '../css/app.css';
import { createInertiaApp, router } from '@inertiajs/react';

import { leaveWhatIsGone } from '@/lib/already-gone';
import { forgetOtherPersonsHistory } from '@/lib/other-persons-history';
import { sendShownPerson } from '@/lib/shown-person';

if (typeof document !== 'undefined') {
    forgetOtherPersonsHistory();
    sendShownPerson();
    leaveWhatIsGone();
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
