import { router } from '@inertiajs/react';

function tell() {
    const { timeZone } = Intl.DateTimeFormat().resolvedOptions();
    const secure = window.location.protocol === 'https:' ? '; secure' : '';
    document.cookie = `time_zone=${timeZone}; path=/; max-age=31536000; samesite=lax${secure}`;
}

/** Tells the server where the person is (src/http/time_zone.rs). Again with each visit, because they can travel. */
export function tellTimeZone() {
    tell();
    router.on('start', tell);
}
