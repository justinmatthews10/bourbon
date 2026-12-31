import { Link } from '@inertiajs/react';

import { MarkedSlot, MarkWords } from '@/components/bottle-mark';
import { Icon } from '@/components/icon';
import type { FriendCard as Card } from '@/types/friends';

function Line({ owned, wished, hint }: Pick<Card, 'owned' | 'wished' | 'hint'>) {
    if (owned === null) return wished === null ? null : 'Shares a wishlist only';
    if (hint?.kind === 'want') {
        return (
            <>
                <span>{owned} owned</span>
                <MarkWords mark="want">{hint.count} you want</MarkWords>
            </>
        );
    }

    return `${owned} owned${hint ? ` · ${hint.count} new to you` : ''}`;
}

/** A friend at a glance (story 8.7). All of it opens their page. */
export function FriendCard({ friend: { id, name, owned, wished, hint, bottles, more } }: { friend: Card }) {
    return (
        <li
            data-testid="friend"
            className="relative rounded-lg border-2 bg-panel p-3 hover:bg-slot/40 has-[a:focus-visible]:ring-[3px] has-[a:focus-visible]:ring-ring"
        >
            <div className="flex min-h-11 items-start gap-2">
                <div className="min-w-0 flex-1">
                    <h2 className="text-[17px] leading-6 font-medium wrap-anywhere">
                        {/* Covers the card, so a screen reader hears only the name for the link. */}
                        <Link
                            href={`/friends/${id}`}
                            className="outline-none after:absolute after:inset-0 after:z-1 after:rounded-lg"
                        >
                            {name}
                        </Link>
                    </h2>
                    <p data-testid="friend-hint" className="flex flex-wrap gap-x-3 text-sm text-muted-foreground">
                        <Line owned={owned} wished={wished} hint={hint} />
                    </p>
                </div>
                <Icon name="next" stroke={2} />
            </div>
            {bottles.length > 0 && (
                <ul
                    aria-label={owned === null ? 'On their wishlist' : 'Newest in their stash'}
                    className="mt-2.5 flex flex-wrap gap-2.5"
                >
                    {bottles.map((whiskey) => (
                        <li key={whiskey.product.id}>
                            <MarkedSlot whiskey={whiskey} />
                        </li>
                    ))}
                    {more > 0 && (
                        <li
                            data-testid="more-bottles"
                            className="flex size-[52px] items-center justify-center rounded-md bg-slot text-sm font-medium text-muted-foreground"
                        >
                            <span aria-hidden="true">+{more}</span>
                            <span className="sr-only">{more} more</span>
                        </li>
                    )}
                </ul>
            )}
        </li>
    );
}
