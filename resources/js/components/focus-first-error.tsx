import { useEffect, useRef } from 'react';

/** Place inside a form: after a failed submit, focuses the first field marked invalid. */
export function FocusFirstError({ errors }: { errors: object }) {
    const anchor = useRef<HTMLSpanElement>(null);

    // An effect, so the field already points at its message when focus lands on it.
    useEffect(() => {
        anchor.current?.closest('form')?.querySelector<HTMLElement>('[aria-invalid="true"]')?.focus();
    }, [errors]);

    return <span ref={anchor} hidden />;
}
