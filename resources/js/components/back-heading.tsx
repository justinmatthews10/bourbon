import { Link } from '@inertiajs/react';

import { Icon, iconButton } from '@/components/icon';
import { cn } from '@/lib/utils';

export function BackLink({ href, label }: { href: string; label: string }) {
    return (
        <Link href={href} aria-label={label} className={cn(iconButton, '-ml-3')}>
            <Icon name="back" className="size-5.5" />
        </Link>
    );
}

/** The top of a page that's one step below Friends. */
export function BackHeading({
    title,
    href = '/friends',
    label = 'Back to Friends',
}: {
    title: string;
    href?: string;
    label?: string;
}) {
    return (
        <div className="flex items-center gap-1">
            <BackLink href={href} label={label} />
            <h1 className="font-display text-[22px] font-medium tracking-wide">{title}</h1>
        </div>
    );
}
