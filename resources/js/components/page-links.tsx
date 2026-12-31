import { Link } from '@inertiajs/react';

import { Button } from '@/components/ui/button';

interface PageLinksProps {
    label: string;
    page: number;
    last: number;
    address: (page: number) => string;
    previous?: string;
    next?: string;
    /** For a list further down a page. */
    preserveScroll?: boolean;
    /** For a page that keeps something open, such as the details of a bottle. */
    preserveState?: boolean;
}

export function PageLinks({
    label,
    page,
    last,
    address,
    previous = 'Previous',
    next = 'Next',
    preserveScroll = false,
    preserveState = false,
}: PageLinksProps) {
    if (last === 1) return null;

    return (
        <nav aria-label={label} className="mt-4 flex flex-wrap items-center justify-between gap-2">
            {page > 1 && (
                <Button asChild variant="outline" size="touch">
                    <Link href={address(page - 1)} preserveScroll={preserveScroll} preserveState={preserveState}>
                        {previous}
                    </Link>
                </Button>
            )}
            <span className="text-sm">
                Page {page} of {last}
            </span>
            {page < last && (
                <Button asChild variant="outline" size="touch">
                    <Link href={address(page + 1)} preserveScroll={preserveScroll} preserveState={preserveState}>
                        {next}
                    </Link>
                </Button>
            )}
        </nav>
    );
}
