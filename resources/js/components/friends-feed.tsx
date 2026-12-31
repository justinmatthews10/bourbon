import { Link } from '@inertiajs/react';
import type { ReactNode } from 'react';

import { PageLinks } from '@/components/page-links';
import { describeStars, Stars } from '@/components/stars';
import { describeDay } from '@/lib/dates';
import type { Feed, FeedLine, FeedWhiskey } from '@/types/friends';

const linkStyle = 'font-medium text-primary underline';

const WhiskeyLink = ({ whiskey }: { whiskey: FeedWhiskey }) => (
    <Link href={`/catalog/${whiskey.id}`} className={linkStyle}>
        {whiskey.name}
    </Link>
);

/** What comes after the friend's name. */
function describe(line: FeedLine): ReactNode {
    if (line.kind === 'rated')
        return (
            <>
                rated <WhiskeyLink whiskey={line.whiskey} />
            </>
        );
    if (line.kind === 'found')
        return (
            <>
                found <WhiskeyLink whiskey={line.whiskey} />
            </>
        );

    const [first, ...others] = line.whiskeys;
    const only = others.length === 0 && first && <WhiskeyLink whiskey={first} />;
    if (line.kind === 'wished')
        return only ? <>added {only} to their wishlist</> : `added ${line.whiskeys.length} whiskeys to their wishlist`;

    const bottles = line.bottles === 1 ? 'a bottle' : `${line.bottles} bottles`;
    return only ? (
        <>
            added {bottles} of {only}
        </>
    ) : (
        `added ${bottles}`
    );
}

function Whiskeys({ whiskeys }: { whiskeys: FeedWhiskey[] }) {
    return (
        <details>
            <summary className="flex min-h-11 cursor-pointer items-center text-primary underline">
                Show the {whiskeys.length} whiskeys
            </summary>
            <ul>
                {whiskeys.map((whiskey) => (
                    <li key={whiskey.id}>
                        <Link
                            href={`/catalog/${whiskey.id}`}
                            className={`flex min-h-11 items-center wrap-anywhere ${linkStyle}`}
                        >
                            {whiskey.name}
                        </Link>
                    </li>
                ))}
            </ul>
        </details>
    );
}

function News({ line }: { line: FeedLine }) {
    return (
        <li data-testid="feed-line" className="grid gap-1 border-t py-4">
            <p className="wrap-anywhere">
                <Link href={`/friends/${line.friend.id}`} className={linkStyle}>
                    {line.friend.name}
                </Link>{' '}
                {describe(line)}
            </p>
            {line.kind === 'rated' && (
                <p className="flex flex-wrap items-center gap-2">
                    <Stars stars={Number(line.stars)} />
                    {describeStars(line.stars)}
                </p>
            )}
            <p className="text-sm text-muted-foreground">
                {describeDay(line.day)}
                {line.kind === 'rated' && line.tasted_on && ` · Tasted ${describeDay(line.tasted_on)}`}
            </p>
            {'whiskeys' in line && line.whiskeys.length > 1 && <Whiskeys whiskeys={line.whiskeys} />}
        </li>
    );
}

/** What friends did lately (story 8.5). */
export function FriendsFeed({ feed }: { feed: Feed }) {
    return (
        <section aria-labelledby="feed-heading" data-testid="feed" className="min-w-0 rounded-lg border-2 bg-panel p-4">
            <h2 id="feed-heading" className="text-lg font-medium">
                News from friends
            </h2>
            {feed.lines.length === 0 ? (
                <p className="mt-2">Nothing new from your friends.</p>
            ) : (
                <ul className="mt-4">
                    {feed.lines.map((line) => (
                        <News key={line.key} line={line} />
                    ))}
                </ul>
            )}
            <PageLinks
                label="Pages of news"
                page={feed.page}
                last={feed.last_page}
                address={(page) => `/friends/news?page=${page}`}
                previous="Newer"
                next="Older"
            />
        </section>
    );
}
