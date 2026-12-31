import type { NewsLine } from '@/types/friends';

/** What friends did, one line each (story 8.13). On the news page, and the first few on Friends. */
export function NewsLines({ lines }: { lines: NewsLine[] }) {
    if (lines.length === 0) return <p>Nothing new from your friends.</p>;

    return null;
}
