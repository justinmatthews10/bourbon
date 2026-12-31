import { Link } from '@inertiajs/react';
import type { ReactNode } from 'react';

import { Rarity } from '@/components/rarity';
import { StashPicture } from '@/components/stash-picture';
import type { ListedWhiskey } from '@/types/analytics';

/** A whiskey the way the stash shows it, with what this list says about it below. */
export function WhiskeyRow({ whiskey, children }: { whiskey: ListedWhiskey; children: ReactNode }) {
    const { id, name, brand, availability } = whiskey;

    return (
        <li data-testid="whiskey" className="flex items-center gap-3 border-t py-4">
            <StashPicture bourbon={whiskey} className="h-16 w-12 shrink-0" />
            <div className="min-w-0">
                <Link
                    href={`/catalog/${id}`}
                    className="inline-flex min-h-11 max-w-full items-center font-medium underline"
                >
                    <span className="min-w-0 wrap-anywhere">{name}</span>
                </Link>
                {brand !== name && <p className="text-sm wrap-anywhere text-muted-foreground">{brand}</p>}
                {availability && (
                    <p className="text-sm">
                        <Rarity availability={availability} />
                    </p>
                )}
                {children}
            </div>
        </li>
    );
}

/** `undefined` when they're all there. */
export const describeRest = (shown: number, total: number) =>
    total > shown ? `Showing ${shown} of ${total} whiskeys.` : undefined;
