import type { ReactNode } from 'react';

/** Someone in a list by username, and the button for them. `null` is someone who removed it. */
export const personName = (username: string | null) => (username ? `@${username}` : 'Someone without a username');

interface PersonRowProps {
    username: string | null;
    children: ReactNode;
    'data-testid': string;
}

export function PersonRow({ username, children, 'data-testid': testId }: PersonRowProps) {
    return (
        <li
            data-testid={testId}
            className="flex min-h-16 flex-wrap items-center justify-between gap-x-3 gap-y-1 border-t py-2.5 last:pb-0"
        >
            <span className="min-w-0 wrap-anywhere">{personName(username)}</span>
            {children}
        </li>
    );
}
