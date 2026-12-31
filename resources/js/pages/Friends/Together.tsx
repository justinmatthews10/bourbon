import { FriendHeader } from '@/components/friend-header';
import { AppLayout } from '@/layouts/app-layout';
import type { FriendProfile } from '@/types/friends';

/** What the two have for each other (story 8.11). */
export default function FriendsTogether({ profile }: { profile: FriendProfile }) {
    return (
        <AppLayout title={`You and ${profile.friend.name}`}>
            <FriendHeader profile={profile} part="together" />
        </AppLayout>
    );
}
