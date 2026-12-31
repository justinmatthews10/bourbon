import { BackHeading } from '@/components/back-heading';
import { FriendsFeed } from '@/components/friends-feed';
import { AppLayout } from '@/layouts/app-layout';
import type { Feed } from '@/types/friends';

/** Everything friends did lately (story 8.13). */
export default function FriendsNews({ feed }: { feed: Feed }) {
    return (
        <AppLayout title="News">
            <div className="mx-auto grid max-w-[720px] gap-4">
                <BackHeading title="News" />
                <FriendsFeed feed={feed} />
            </div>
        </AppLayout>
    );
}
