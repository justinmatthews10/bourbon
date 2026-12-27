import { Form, usePage } from '@inertiajs/react';
import * as React from 'react';

import { RequestProblem } from '@/components/request-problem';
import { Button } from '@/components/ui/button';

interface ConfirmRemoveProps {
    /** Where the DELETE goes. */
    action: string;
    /** What the page showed, so the server can refuse if it changed since. */
    shown?: Record<string, string | number>;
    /** The button that asks. `name` is what a screen reader says, when there are several on the page. */
    label?: string;
    name?: string;
    /** The question, such as "Remove this tasting?". */
    title: string;
    confirmLabel?: string;
    /** What's lost. */
    children: React.ReactNode;
    'data-testid': string;
}

type AnswersProps = Pick<ConfirmRemoveProps, 'action' | 'shown' | 'confirmLabel' | 'data-testid'> & {
    onSending: (sending: boolean) => void;
    onKeep: () => void;
};

function Answers({ action, shown = {}, confirmLabel, onSending, onKeep, 'data-testid': testId }: AnswersProps) {
    return (
        <Form
            action={action}
            method="delete"
            options={{ preserveScroll: true }}
            onStart={() => onSending(true)}
            onFinish={() => onSending(false)}
            className="flex flex-wrap gap-3"
        >
            {({ processing }) => (
                <>
                    {Object.entries(shown).map(([field, value]) => (
                        <input key={field} type="hidden" name={field} value={value} />
                    ))}
                    {/* First, so it has focus when the dialog opens. */}
                    <Button type="button" variant="outline" size="touch" onClick={onKeep}>
                        Keep it
                    </Button>
                    <Button type="submit" variant="destructive" size="touch" disabled={processing} data-testid={testId}>
                        {processing ? 'Removing…' : confirmLabel}
                    </Button>
                </>
            )}
        </Form>
    );
}

/** A button that asks before it removes something. */
export function ConfirmRemove({
    action,
    shown,
    label = 'Remove',
    name,
    title,
    confirmLabel = 'Remove',
    children,
    'data-testid': testId,
}: ConfirmRemoveProps) {
    const id = React.useId();
    const [open, setOpen] = React.useState(false);
    /** What the page showed when they were asked. It can get newer behind the question, which isn't about that. */
    const [askedAbout, setAskedAbout] = React.useState(shown);
    const dialog = React.useRef<HTMLDialogElement>(null);
    const opener = React.useRef<HTMLButtonElement>(null);
    const sending = React.useRef(false);
    const answered = React.useRef(false);
    const { props } = usePage();

    // The browser's own dialog: it keeps focus inside and closes on Esc.
    React.useEffect(() => {
        if (open) dialog.current?.showModal();
    }, [open]);

    // Its answer came back, not something else the page asked for. A layout effect, so the dialog is out of the way when the page's message takes focus.
    React.useLayoutEffect(() => {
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
                    setAskedAbout(shown);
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
                data-testid={`${testId}-dialog`}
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
                        <Answers
                            action={action}
                            shown={askedAbout}
                            confirmLabel={confirmLabel}
                            onSending={(now) => (sending.current = now)}
                            onKeep={() => dialog.current?.close()}
                            data-testid={`${testId}-confirm`}
                        />
                    </>
                )}
            </dialog>
        </>
    );
}
