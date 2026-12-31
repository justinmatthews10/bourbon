import { FriendHeader } from '@/components/friend-header';
import { AppLayout } from '@/layouts/app-layout';
import type { FriendProfile } from '@/types/friends';

/** The person's own page, as their friends see it (story 8.9). */
export default function FriendsPreview({ profile }: { profile: FriendProfile }) {
    return (
        <AppLayout title={'Your page as a friend sees it'}>
            <FriendHeader profile={profile} part={null} />
        </AppLayout>
    );
}
