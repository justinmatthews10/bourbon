import { FriendHeader } from '@/components/friend-header';
import { FriendStash } from '@/components/friend-stash';
import type { Stash } from '@/components/stash-browser';
import { AppLayout } from '@/layouts/app-layout';
import type { Asked } from '@/lib/stash';
import type { FriendProfile } from '@/types/friends';

type FriendProps = Omit<Asked, 'path'> & Omit<Stash, 'totals'> & { profile: FriendProfile };

/** A friend's stash (story 8.10). */
export default function FriendShow({ profile, ...stash }: FriendProps) {
    return (
        <AppLayout title={profile.friend.name}>
            <FriendStash
                path={`/friends/${profile.friend.id}`}
                profile={profile}
                top={<FriendHeader profile={profile} part="stash" />}
                {...stash}
            />
        </AppLayout>
    );
}
