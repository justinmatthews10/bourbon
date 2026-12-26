import { usePage } from '@inertiajs/react';
import { useEffect, useRef } from 'react';

/** A one-time message from the page before. It takes focus so screen readers read it out. */
export function StatusMessage() {
    const { status } = usePage().props;
    const message = useRef<HTMLParagraphElement>(null);

    useEffect(() => {
        if (status) message.current?.focus();
    }, [status]);

    if (!status) return null;

    return (
        <p
            ref={message}
            role="status"
            tabIndex={-1}
            data-testid="status"
            className="mb-4 rounded-md border p-3 text-sm wrap-anywhere outline-none"
        >
            {status}
        </p>
    );
}
