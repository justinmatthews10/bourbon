import { useEffect, useRef } from 'react';

import { watchForm } from '@/lib/ask-before-leaving';

/** Place inside a form: leaving with something changed and not saved asks first. */
export function AskBeforeLeaving() {
    const anchor = useRef<HTMLSpanElement>(null);

    useEffect(() => watchForm(anchor.current!.closest('form')!), []);

    return <span ref={anchor} hidden />;
}
