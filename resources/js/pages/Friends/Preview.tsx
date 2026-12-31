import { FriendHeader } from '@/components/friend-header';
import { FriendStash } from '@/components/friend-stash';
import type { Stash } from '@/components/stash-browser';
import { AppLayout } from '@/layouts/app-layout';
import { notice } from '@/lib/notice';
import type { Asked } from '@/lib/stash';
import { cn } from '@/lib/utils';
import type { FriendProfile } from '@/types/friends';

type PreviewProps = Omit<Asked, 'path'> & Omit<Stash, 'totals'> & { profile: FriendProfile };

/** The person's own page, as their friends see it by the switches of now (story 8.9). */
export default function FriendsPreview({ profile, ...stash }: PreviewProps) {
    return (
        <AppLayout title="Your page as a friend sees it">
            <FriendStash
                path="/friends/preview"
                profile={profile}
                preview
                top={
                    <>
                        <p data-testid="preview-banner" className={cn(notice, 'mb-3 border-primary bg-slot')}>
                            This is your page as a friend sees it now.
                            {profile.shares.stash && ' They also see stats made from your stash.'} Nothing here can be
                            changed.
                        </p>
                        <FriendHeader profile={profile} part={null} />
                    </>
                }
                {...stash}
            />
        </AppLayout>
    );
}
