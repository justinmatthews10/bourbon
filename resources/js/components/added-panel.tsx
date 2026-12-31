import { Link } from '@inertiajs/react';
import type { Ref } from 'react';

import { Button } from '@/components/ui/button';
import { rateAddress } from '@/lib/shelf';

interface AddedPanelProps {
    ref: Ref<HTMLDivElement>;
    message: Ref<HTMLParagraphElement>;
    /** The bourbon's id, and what was added. */
    added: { product: number; message: string };
}

/** After adding bottles: that it worked, and where to go next. Filled, not outlined: an outline looks like a search box. */
export function AddedPanel({ ref, message, added }: AddedPanelProps) {
    return (
        <div
            ref={ref}
            data-testid="added"
            className="mx-auto mb-4 max-w-[720px] scroll-my-4 rounded-lg bg-slot p-4 lg:max-w-4xl"
        >
            <div className="flex items-center gap-3">
                <svg
                    aria-hidden="true"
                    viewBox="0 0 24 24"
                    fill="none"
                    strokeWidth="2.5"
                    strokeLinecap="round"
                    strokeLinejoin="round"
                    className="size-9 shrink-0 rounded-full bg-primary stroke-primary-foreground p-1.5"
                >
                    <path d="M5 13l4.5 4.5L19 7.5" />
                </svg>
                <p
                    ref={message}
                    role="status"
                    tabIndex={-1}
                    data-testid="status"
                    className="min-w-0 text-lg font-medium wrap-anywhere outline-none"
                >
                    {added.message}
                </p>
            </div>
            <div className="mt-4 flex flex-wrap gap-2">
                <Button asChild size="touch">
                    <Link href="/shelf">View my stash</Link>
                </Button>
                <Button asChild variant="outline" size="touch">
                    <Link href="/catalog">Add another whiskey</Link>
                </Button>
                <Button asChild variant="outline" size="touch">
                    <Link href={rateAddress(added.product)}>Rate a pour</Link>
                </Button>
            </div>
        </div>
    );
}
