import { usePage } from '@inertiajs/react';
import { useEffect, useId, useLayoutEffect, useRef, useState, type ReactNode } from 'react';

import { RequestProblem } from '@/components/request-problem';
import { Button } from '@/components/ui/button';

interface Answering {
    /** Closes it without doing anything. */
    cancel: () => void;
    /** Tells that an answer is on its way, so the dialog closes when the page has it. */
    onSending: (sending: boolean) => void;
}

interface ConfirmDialogProps {
    /** On the button that asks. */
    label: string;
    /** What a screen reader says for that button, when there are several on the page. */
    name?: string;
    /** The question, such as "Remove this tasting?". */
    title: string;
    /** What's lost. */
    children: ReactNode;
    /** The buttons that answer it. The one that changes nothing goes first, so it has focus when the dialog opens. */
    answers: (answering: Answering) => ReactNode;
    onOpen?: () => void;
    'data-testid'?: string;
}

/** A button that asks before something is lost. */
export function ConfirmDialog({
    label,
    name,
    title,
    children,
    answers,
    onOpen,
    'data-testid': testId,
}: ConfirmDialogProps) {
    const id = useId();
    const [open, setOpen] = useState(false);
    const dialog = useRef<HTMLDialogElement>(null);
    const opener = useRef<HTMLButtonElement>(null);
    const sending = useRef(false);
    const answered = useRef(false);
    const { props } = usePage();

    // The browser's own dialog: it keeps focus inside and closes on Esc.
    useEffect(() => {
        if (open) dialog.current?.showModal();
    }, [open]);

    // Its answer came back, not something else the page asked for. A layout effect, so the dialog is out of the way when the page's message takes focus.
    useLayoutEffect(() => {
        if (!sending.current) return;
        answered.current = !!dialog.current?.open;
        dialog.current?.close();
    }, [props]);

    function closed() {
        setOpen(false);
        // Safari doesn't do this by itself, because it doesn't focus a button that's clicked.
        if (!answered.current) opener.current?.focus();
        answered.current = false;
    }

    return (
        <>
            <Button
                ref={opener}
                type="button"
                variant="outline"
                size="touch"
                aria-label={name}
                aria-haspopup="dialog"
                data-testid={testId}
                onClick={() => {
                    onOpen?.();
                    setOpen(true);
                }}
            >
                {label}
            </Button>
            <dialog
                ref={dialog}
                role="alertdialog"
                aria-labelledby={`${id}-title`}
                aria-describedby={`${id}-text`}
                data-testid={testId && `${testId}-dialog`}
                onClose={closed}
                className="m-auto w-[calc(100%-2rem)] max-w-md rounded-lg border-2 bg-panel p-5 text-foreground backdrop:bg-black/60"
            >
                {open && (
                    <>
                        <h2 id={`${id}-title`} className="text-lg font-medium wrap-anywhere">
                            {title}
                        </h2>
                        <div id={`${id}-text`} className="mt-2 mb-5 wrap-anywhere">
                            {children}
                        </div>
                        {/* The page behind can't be read while this is open, so a failed try is explained here too. */}
                        <RequestProblem />
                        {answers({
                            cancel: () => dialog.current?.close(),
                            onSending: (now) => (sending.current = now),
                        })}
                    </>
                )}
            </dialog>
        </>
    );
}
