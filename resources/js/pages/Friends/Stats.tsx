import { FriendHeader } from '@/components/friend-header';
import { AppLayout } from '@/layouts/app-layout';
import type { FriendProfile } from '@/types/friends';

/** What a friend's visible shelf says about their taste (story 8.12). */
export default function FriendsStats({ profile }: { profile: FriendProfile }) {
    return (
        <AppLayout title={`${profile.friend.name}: stats`}>
            <FriendHeader profile={profile} part="stats" />
        </AppLayout>
    );
}
