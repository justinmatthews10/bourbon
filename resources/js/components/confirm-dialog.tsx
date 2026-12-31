import { useId, type ReactNode } from 'react';

import { RequestProblem } from '@/components/request-problem';
import { Button } from '@/components/ui/button';
import { useAnswerDialog } from '@/lib/answer-dialog';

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
    const { dialog, opener, open, show, close, closed, onSending } = useAnswerDialog();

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
                    show();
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
                            cancel: close,
                            onSending,
                        })}
                    </>
                )}
            </dialog>
        </>
    );
}
