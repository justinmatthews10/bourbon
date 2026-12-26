import { usePage } from '@inertiajs/react';
import { useEffect, useRef } from 'react';

/** A one-time message from the page before. It takes focus so screen readers read it out. */
export function StatusMessage() {
    const { props } = usePage();
    const { status } = props;
    const message = useRef<HTMLParagraphElement>(null);

    useEffect(() => {
        // On `props`, not `status`: the same message twice in a row is read out twice.
        if (props.status) message.current?.focus();
    }, [props]);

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
