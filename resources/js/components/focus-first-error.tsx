import { useEffect, useRef } from 'react';

/** Place inside a form: after a failed submit, focuses the first field marked invalid, with its message in view. */
export function FocusFirstError({ errors }: { errors: object }) {
    const anchor = useRef<HTMLSpanElement>(null);

    // An effect, so the field already points at its message when focus lands on it.
    useEffect(() => {
        const field = anchor.current?.closest('form')?.querySelector<HTMLElement>('[aria-invalid="true"]');
        if (!field) return;
        field.focus();
        // Focus scrolls only the field into view. Its message is below it, and can be behind the tab bar.
        for (const id of field.getAttribute('aria-describedby')?.split(' ') ?? [])
            document.getElementById(id)?.scrollIntoView({ block: 'nearest' });
        // Where both don't fit, the field wins.
        field.scrollIntoView({ block: 'nearest' });
    }, [errors]);

    return <span ref={anchor} hidden />;
}
