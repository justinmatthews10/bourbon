import { usePage } from '@inertiajs/react';
import { useEffect, useLayoutEffect, useRef, useState } from 'react';

/** The browser's own dialog, opened by a button, that closes when what was answered in it has come back. */
export function useAnswerDialog() {
    const [open, setOpen] = useState(false);
    const dialog = useRef<HTMLDialogElement>(null);
    const opener = useRef<HTMLButtonElement>(null);
    const sending = useRef(false);
    const answered = useRef(false);
    const { props } = usePage();

    // The browser's own keeps focus inside and closes on Esc.
    useEffect(() => {
        if (open) dialog.current?.showModal();
    }, [open]);

    // Its answer came back, not something else the page asked for. A layout effect, so the dialog is out of the way when the page's message takes focus.
    useLayoutEffect(() => {
        if (!sending.current) return;
        answered.current = !!dialog.current?.open;
        dialog.current?.close();
    }, [props]);

    return {
        dialog,
        opener,
        open,
        show: () => setOpen(true),
        /** Without doing anything. */
        close: () => dialog.current?.close(),
        /** For the dialog's `onClose`. */
        closed: () => {
            setOpen(false);
            // Safari doesn't do this by itself, because it doesn't focus a button that's clicked.
            if (!answered.current) opener.current?.focus();
            answered.current = false;
        },
        /** Tells that an answer is on its way, so the dialog closes when the page has it. */
        onSending: (now: boolean) => void (sending.current = now),
    };
}
