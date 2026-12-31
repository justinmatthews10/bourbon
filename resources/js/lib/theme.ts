import { useState } from 'react';

/** `system` is no choice: the device decides, also when it changes with the time of day. */
export type Theme = 'system' | 'light' | 'dark';

function shown(): Theme {
    const { classList } = document.documentElement;
    if (classList.contains('dark')) return 'dark';

    return classList.contains('light') ? 'light' : 'system';
}

/** The server puts the choice on the page as it opens (src/http/middleware/theme.rs), so the wrong colors never flash. */
function remember(theme: Theme) {
    const secure = window.location.protocol === 'https:' ? '; secure' : '';
    const kept = theme === 'system' ? 0 : 34560000;
    document.cookie = `theme=${theme}; path=/; max-age=${kept}; samesite=lax${secure}`;
}

/** Kept on this device only: a phone in a bright store and a desktop at night suit different colors. */
export function useTheme() {
    const [theme, setTheme] = useState(shown);

    function choose(theme: Theme) {
        const { classList } = document.documentElement;
        classList.remove('light', 'dark');
        if (theme !== 'system') classList.add(theme);
        remember(theme);
        setTheme(theme);
    }

    return [theme, choose] as const;
}
