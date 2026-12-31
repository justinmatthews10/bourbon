import { useEffect, useRef } from 'react';

import { notice } from '@/lib/notice';
import { cn } from '@/lib/utils';

/** Why nothing was saved, when it isn't about one field. It takes focus, so it's read out and scrolls into view. */
export function WholeFormError({ errors }: { errors: Record<string, string> }) {
    const message = useRef<HTMLParagraphElement>(null);

    useEffect(() => {
        if (errors.form) message.current?.focus();
    }, [errors]);

    if (!errors.form) return null;

    return (
        <p
            ref={message}
            tabIndex={-1}
            data-testid="form-error"
            className={cn(notice, 'border-destructive bg-panel text-destructive outline-none')}
        >
            {errors.form}
        </p>
    );
}
