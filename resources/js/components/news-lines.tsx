import { Link } from '@inertiajs/react';

import { BottleImage } from '@/components/bottle-image';
import { MarkWords } from '@/components/bottle-mark';
import { FriendWhiskey } from '@/components/friend-whiskey';
import { Icon } from '@/components/icon';
import { describeStars, Stars } from '@/components/stars';
import { describeDay, localToday } from '@/lib/dates';
import { firstName } from '@/lib/friends';
import type { NewsLine, NewsWhiskey } from '@/types/friends';

const did: Record<NewsLine['kind'], string> = {
    added: 'added',
    found: 'found',
    rated: 'rated',
    wished: 'is looking for',
};

const short = new Intl.DateTimeFormat('en-US', { month: 'short', day: 'numeric', timeZone: 'UTC' });

/** "Today", "Yesterday" or "Dec 28". */
function describeLately(day: string) {
    const date = new Date(`${day}T00:00:00Z`);
    const daysAgo = (Date.parse(localToday()) - date.getTime()) / 86_400_000;
    // Below 0 if the server hasn't heard the time zone yet and goes by UTC.
    if (daysAgo <= 0) return 'Today';

    return daysAgo === 1 ? 'Yesterday' : short.format(date);
}

/** Who did what, and when. `whiskeys` is how many, where no name follows. */
function Who({ line, whiskeys }: { line: NewsLine; whiskeys?: number }) {
    const { friend } = line;

    return (
        // Its words are close to the whiskey below it, although both links are 44px high.
        <p className="-mt-2 text-sm wrap-anywhere text-muted-foreground">
            <Link
                href={`/friends/${friend.id}`}
                aria-label={friend.name}
                className="inline-flex min-h-11 items-end font-medium text-foreground underline"
            >
                {firstName(friend.name)}
            </Link>{' '}
            {did[line.kind]}
            {whiskeys && ` ${whiskeys} whiskeys`} · {describeLately(line.day)}
        </p>
    );
}

/** Below a whiskey's name: how they rated it, and what I have to do with it. */
function About({ whiskey: { stars, tasted_on: tastedOn, mark } }: { whiskey: NewsWhiskey }) {
    return (
        <>
            {stars && (
                <p className="flex flex-wrap items-center gap-x-2 text-sm">
                    <Stars stars={Number(stars)} />
                    <span aria-hidden="true">{stars}</span>
                    <span className="sr-only">{describeStars(stars)}</span>
                    {tastedOn && <span className="text-muted-foreground">Tasted {describeDay(tastedOn)}</span>}
                </p>
            )}
            {mark && (
                <p>
                    <MarkWords mark={mark} />
                </p>
            )}
        </>
    );
}

/** A day's whiskeys in one line that opens. Closed, it already says which of them are mine or on my wishlist. */
function Several({ line }: { line: NewsLine }) {
    const { whiskeys } = line;
    const marked = (mark: NewsWhiskey['mark']) => whiskeys.filter((whiskey) => whiskey.mark === mark).length;
    const [want, own] = [marked('want'), marked('own')];

    return (
        <li data-testid="feed-line" className="flex gap-3 border-t py-2 first:border-t-0">
            <BottleImage product={whiskeys[0].product} small className="mt-3 h-15 w-9 shrink-0" />
            <div className="min-w-0 flex-1">
                <Who line={line} whiskeys={whiskeys.length} />
                {(want > 0 || own > 0) && (
                    <p className="flex flex-wrap gap-x-4 gap-y-1">
                        {want > 0 && <MarkWords mark="want">{want} on your wishlist</MarkWords>}
                        {own > 0 && <MarkWords mark="own">You own {own}</MarkWords>}
                    </p>
                )}
                <details className="group">
                    <summary className="flex min-h-11 cursor-pointer list-none items-center gap-1 font-medium underline [&::-webkit-details-marker]:hidden">
                        <span className="group-open:hidden">Show the {whiskeys.length} whiskeys</span>
                        <span className="hidden group-open:inline">Hide the {whiskeys.length} whiskeys</span>
                        <Icon name="next" className="size-4 group-open:rotate-90" />
                    </summary>
                    <ul>
                        {whiskeys.map((whiskey) => (
                            <FriendWhiskey key={whiskey.product.id} product={whiskey.product}>
                                <About whiskey={whiskey} />
                            </FriendWhiskey>
                        ))}
                    </ul>
                </details>
            </div>
        </li>
    );
}

/** What friends did, one line each (story 8.13). On the news page, and the first few on Friends. */
export function NewsLines({ lines }: { lines: NewsLine[] }) {
    if (lines.length === 0) return <p className="py-2">Nothing new from your friends.</p>;

    return (
        <ul>
            {lines.map((line) =>
                line.whiskeys.length > 1 ? (
                    <Several key={line.key} line={line} />
                ) : (
                    line.whiskeys.map((whiskey) => (
                        <FriendWhiskey
                            key={line.key}
                            data-testid="feed-line"
                            product={whiskey.product}
                            before={<Who line={line} />}
                        >
                            <About whiskey={whiskey} />
                        </FriendWhiskey>
                    ))
                ),
            )}
        </ul>
    );
}
