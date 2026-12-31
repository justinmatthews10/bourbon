import { Link } from '@inertiajs/react';

import { BackLink } from '@/components/back-heading';
import { PersonMenu } from '@/components/person-menu';
import { firstName } from '@/lib/friends';
import type { FriendProfile } from '@/types/friends';

type Part = 'stash' | 'stats' | 'together';

interface FriendHeaderProps {
    profile: FriendProfile;
    /** The tab that's open. `null` on the person's own preview, which has no tabs. */
    part: Part | null;
}

/** The top of every page about one friend: who it is, the menu, and the tabs. */
export function FriendHeader({ profile: { friend, shares, counts, wished, shown }, part }: FriendHeaderProps) {
    const { id, name, username } = friend;
    const sharesSomething = shares.stash || shares.wishlist;
    const tabs: [Part, string, string][] = [
        ['stash', shares.stash ? 'Stash' : 'Wishlist', `/friends/${id}`],
        // Only the stash has something to count.
        ...(shares.stash ? [['stats', 'Stats', `/friends/${id}/stats`] as [Part, string, string]] : []),
        ['together', `You and ${firstName(name)}`, `/friends/${id}/together`],
    ];
    const line = [
        username && `@${username}`,
        counts && `${counts.owned} owned`,
        counts && `${counts.tasted} tasted`,
        !counts && wished !== null && `${wished} on their wishlist`,
    ].filter(Boolean);

    return (
        <header className="grid gap-3">
            <div className="-mr-2 flex items-center gap-1">
                {shown === null ? (
                    <BackLink href="/friends/sharing" label="Back to What friends see" />
                ) : (
                    <BackLink href="/friends" label="All friends" />
                )}
                <div className="min-w-0 flex-1">
                    <h1 className="font-display text-[22px] leading-7 font-medium tracking-wide wrap-anywhere">
                        {name}
                    </h1>
                    <p data-testid="friend-line" className="text-sm wrap-anywhere text-muted-foreground">
                        {line.join(' · ')}
                    </p>
                </div>
                {shown !== null && <PersonMenu id={id} name={name} shown={shown} isFriend />}
            </div>
            {part && sharesSomething && (
                <nav aria-label={name} className="flex max-w-[440px] overflow-hidden rounded-md border">
                    {tabs.map(([key, label, href]) => (
                        <Link
                            key={key}
                            href={href}
                            aria-current={key === part ? 'page' : undefined}
                            className="flex min-h-11 min-w-0 flex-1 items-center justify-center bg-background px-2 text-center text-sm font-medium sm:px-3 focus-visible:outline-2 focus-visible:-outline-offset-4 focus-visible:outline-current aria-[current]:bg-primary aria-[current]:text-primary-foreground"
                        >
                            <span className="min-w-0 wrap-anywhere">{label}</span>
                        </Link>
                    ))}
                </nav>
            )}
        </header>
    );
}
