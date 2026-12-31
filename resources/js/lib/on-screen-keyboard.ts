import { useSyncExternalStore } from 'react';

/** Safari's own toolbars take up to about 120 pixels of the page. No keyboard is this small. */
const SMALLEST_KEYBOARD_PX = 150;

function subscribe(changed: () => void) {
    const viewport = window.visualViewport;
    viewport?.addEventListener('resize', changed);

    return () => viewport?.removeEventListener('resize', changed);
}

/** The keyboard leaves less of the page visible. So does zooming in, and `scale` takes that back out. */
function isUp() {
    const viewport = window.visualViewport;
    if (!viewport) return false;

    return document.documentElement.clientHeight - viewport.height * viewport.scale > SMALLEST_KEYBOARD_PX;
}

/** Not whether a field has focus: Android can put the keyboard away while the field keeps it. */
export const useOnScreenKeyboard = () => useSyncExternalStore(subscribe, isUp, () => false);
