import { BackHeading } from '@/components/back-heading';
import { NewsLines } from '@/components/news-lines';
import { PageLinks } from '@/components/page-links';
import { AppLayout } from '@/layouts/app-layout';
import type { NewsProps } from '@/types/friends';

/** Everything friends did lately (story 8.13). */
export default function FriendsNews({ lines, page, last_page: last }: NewsProps) {
    return (
        <AppLayout title="News">
            <div className="mx-auto grid max-w-[720px] gap-4">
                <BackHeading title="News" />
                <div data-testid="feed" className="min-w-0 rounded-lg border-2 bg-panel px-3.5 py-2">
                    <NewsLines lines={lines} />
                </div>
                <PageLinks
                    label="Pages of news"
                    page={page}
                    last={last}
                    address={(number) => `/friends/news?page=${number}`}
                    previous="Newer"
                    next="Older"
                />
            </div>
        </AppLayout>
    );
}
