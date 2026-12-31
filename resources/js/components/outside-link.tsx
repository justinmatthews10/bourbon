import type { ReactNode } from 'react';

import { cn } from '@/lib/utils';

interface OutsideLinkProps {
    href: string;
    /** In the middle of a sentence, where a bigger target would push the lines apart. */
    inText?: boolean;
    children: ReactNode;
}

export function OutsideLink({ href, inText = false, children }: OutsideLinkProps) {
    return (
        <a
            href={href}
            target="_blank"
            rel="noreferrer noopener"
            className={cn('underline wrap-anywhere', !inText && 'inline-flex min-h-11 items-center')}
        >
            {children}
            <span className="sr-only"> (opens in a new tab)</span>
        </a>
    );
}
