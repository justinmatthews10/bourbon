import { Link } from '@inertiajs/react';

import { FriendCard } from '@/components/friend-card';
import { FriendRequests } from '@/components/friend-requests';
import { FriendSettingsForm } from '@/components/friend-settings';
import { Icon, iconButton } from '@/components/icon';
import { NewsLines } from '@/components/news-lines';
import { ShareLink } from '@/components/share-link';
import { Button } from '@/components/ui/button';
import { AppLayout } from '@/layouts/app-layout';
import { cn } from '@/lib/utils';
import type { FriendsProps, NewsLine } from '@/types/friends';

function Top({ canAdd }: { canAdd: boolean }) {
    return (
        <div className="flex min-h-11 items-center gap-2">
            <h1 className="min-w-0 flex-1 font-display text-2xl font-medium">Friends</h1>
            <Link href="/friends/sharing" aria-label="What friends see" className={cn(iconButton, 'border')}>
                <Icon name="settings" className="size-5.5" />
            </Link>
            {canAdd && (
                <Button asChild variant="outline" size="touch">
                    <Link href="/friends/find">Add friend</Link>
                </Button>
            )}
        </div>
    );
}

/** Empty slots, as in an empty stash. `url` is `null` until they have a username. */
function Nobody({ url }: { url: string | null }) {
    return (
        <section data-testid="friends-empty" className="rounded-lg border-2 bg-panel p-4">
            <div aria-hidden="true" className="mb-5 flex justify-center gap-2.5">
                {Array.from({ length: 5 }, (_, place) => (
                    <span key={place} className="aspect-square max-w-[52px] flex-1 rounded-md bg-slot" />
                ))}
            </div>
            <h2 className="text-lg font-medium">No friends here yet.</h2>
            <p className="mt-1.5">
                When you both say yes, you can look through each other's stash and see what they're looking for.
                {url === null && ' Pick a username first.'}
            </p>
            {url !== null && (
                <div className="mt-5 grid gap-2">
                    <ShareLink url={url} />
                    <Button asChild variant="outline" size="touch">
                        <Link href="/friends/find">Search for a username</Link>
                    </Button>
                </div>
            )}
        </section>
    );
}

function Latest({ lines }: { lines: NewsLine[] }) {
    return (
        <section aria-labelledby="latest" data-testid="latest" className="rounded-lg border-2 bg-panel px-4 pt-2 pb-4">
            <div className="flex items-center justify-between gap-3">
                <h2 id="latest" className="text-lg font-medium">
                    Latest
                </h2>
                <Link
                    href="/friends/news"
                    aria-label="See all news"
                    className="inline-flex min-h-11 items-center underline"
                >
                    See all
                </Link>
            </div>
            <NewsLines lines={lines} />
        </section>
    );
}

export default function FriendsIndex({ settings, share_url: url, requests, friends, latest }: FriendsProps) {
    return (
        <AppLayout title="Friends">
            <div className="mx-auto grid max-w-[720px] gap-4 lg:max-w-[1280px]">
                <Top canAdd={url !== null && friends.length > 0} />
                {settings.username === null && <FriendSettingsForm settings={settings} />}
                <FriendRequests requests={requests} />
                {friends.length > 0 ? (
                    <div className="grid gap-4 lg:grid-cols-[minmax(0,1fr)_320px] lg:items-start lg:gap-6">
                        <ul
                            aria-label="Your friends"
                            className="grid gap-4 lg:grid-cols-[repeat(auto-fill,minmax(320px,1fr))]"
                        >
                            {friends.map((friend) => (
                                <FriendCard key={friend.id} friend={friend} />
                            ))}
                        </ul>
                        <Latest lines={latest} />
                    </div>
                ) : (
                    <Nobody url={url} />
                )}
            </div>
        </AppLayout>
    );
}
