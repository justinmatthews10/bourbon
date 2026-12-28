import { AddFriend } from '@/components/add-friend';
import { FriendList } from '@/components/friend-list';
import { FriendRequests } from '@/components/friend-requests';
import { FriendSettingsForm } from '@/components/friend-settings';
import { FriendsFeed } from '@/components/friends-feed';
import { ShareUsername } from '@/components/share-username';
import { AppLayout } from '@/layouts/app-layout';
import type { FriendsProps } from '@/types/friends';

export default function FriendsIndex({ settings, share_url: url, requests, blocked, friends, feed }: FriendsProps) {
    return (
        <AppLayout title="Friends" tabBarAtEnd>
            <div className="mx-auto grid max-w-[720px] gap-4">
                <h1 className="font-display text-2xl font-medium">Friends</h1>
                {settings.username === null && <FriendSettingsForm settings={settings} />}
                <FriendRequests requests={requests} />
                {friends.length > 0 ? (
                    <FriendsFeed feed={feed} />
                ) : (
                    <section data-testid="friends-empty" className="rounded-lg border-2 bg-panel p-4">
                        <h2 className="text-lg font-medium">No friends here yet.</h2>
                        <p className="mt-2">Search for a username, or share yours.</p>
                    </section>
                )}
                {settings.username !== null && <AddFriend />}
                {url && <ShareUsername url={url} />}
                <FriendList friends={friends} blocked={blocked} />
            </div>
        </AppLayout>
    );
}
