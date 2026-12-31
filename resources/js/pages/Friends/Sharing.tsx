import { BackHeading } from '@/components/back-heading';
import { FriendSettingsForm } from '@/components/friend-settings';
import { AppLayout } from '@/layouts/app-layout';
import type { SharingProps } from '@/types/friends';

/** What friends see, and who can't find the person (story 8.9). */
export default function FriendsSharing({ settings }: SharingProps) {
    return (
        <AppLayout title="What friends see">
            <div className="mx-auto grid max-w-[720px] gap-4">
                <BackHeading title="What friends see" />
                <FriendSettingsForm settings={settings} />
            </div>
        </AppLayout>
    );
}
