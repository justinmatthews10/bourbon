import { Link } from '@inertiajs/react';
import type { ReactNode } from 'react';

import { BottleImage } from '@/components/bottle-image';
import type { Product } from '@/types';

interface FriendWhiskeyProps {
    product: Product;
    /** Above its name, such as who did what with it. */
    before?: ReactNode;
    /** Below its name. */
    children?: ReactNode;
    /** At the end of the row. */
    action?: ReactNode;
    'data-testid'?: string;
}

/** A row about a whiskey and a friend, in the news and in "You and Robin". */
export function FriendWhiskey({ product, before, children, action, 'data-testid': testId }: FriendWhiskeyProps) {
    return (
        <li data-testid={testId} className="flex items-center gap-3 border-t py-2 first:border-t-0">
            <BottleImage product={product} small className="h-15 w-9 shrink-0" />
            <div className="min-w-0 flex-1">
                {before}
                <Link
                    href={`/catalog/${product.id}`}
                    className="inline-flex min-h-11 max-w-full items-center font-medium underline"
                >
                    <span className="min-w-0 wrap-anywhere">{product.name}</span>
                </Link>
                {children}
            </div>
            {action}
        </li>
    );
}
