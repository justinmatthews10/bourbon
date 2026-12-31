import { useEffect, useRef } from 'react';

import { watchForm } from '@/lib/ask-before-leaving';

/** Place inside a form: leaving with something changed and not saved asks first. */
export function AskBeforeLeaving({
    question = 'Leave without saving? What you typed will be gone.',
}: {
    question?: string;
}) {
    const anchor = useRef<HTMLSpanElement>(null);

    useEffect(() => watchForm(anchor.current!.closest('form')!, question), [question]);

    return <span ref={anchor} hidden />;
}
