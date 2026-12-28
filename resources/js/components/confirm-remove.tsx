import { Form } from '@inertiajs/react';
import * as React from 'react';

import { ConfirmDialog } from '@/components/confirm-dialog';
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
    /** What the page showed when they were asked. It can get newer behind the question, which isn't about that. */
    const [askedAbout, setAskedAbout] = React.useState(shown);

    return (
        <ConfirmDialog
            label={label}
            name={name}
            title={title}
            onOpen={() => setAskedAbout(shown)}
            answers={({ cancel, onSending }) => (
                <Answers
                    action={action}
                    shown={askedAbout}
                    confirmLabel={confirmLabel}
                    onSending={onSending}
                    onKeep={cancel}
                    data-testid={`${testId}-confirm`}
                />
            )}
            data-testid={testId}
        >
            {children}
        </ConfirmDialog>
    );
}
