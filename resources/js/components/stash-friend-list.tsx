import { Link } from '@inertiajs/react';
import type { ReactNode } from 'react';

import { MarkWords } from '@/components/bottle-mark';
import { Rarity } from '@/components/rarity';
import { StashPicture } from '@/components/stash-picture';
import { Stars } from '@/components/stars';
import { describeBottles } from '@/lib/shelf';
import type { StashBourbon, Whose } from '@/lib/stash';
import { countStoppers, type Stoppers } from '@/lib/stoppers';

function Rated({ by, stars, ...props }: { by: string; stars: string; 'data-testid': string }) {
    return (
        <span {...props} className="flex flex-wrap items-center gap-x-1.5 text-sm">
            <span className="min-w-0 wrap-anywhere">{by}</span> <Stars stars={Number(stars)} />{' '}
            <span>
                {stars}
                <span className="sr-only"> of 5 stars</span>
            </span>
        </span>
    );
}

/** The latest stars of both, and what the person looking has of it. */
export function BothSides({ bourbon: { my_rating: rating, mine }, whose }: { bourbon: StashBourbon; whose: Whose }) {
    return (
        <>
            {rating && <Rated by={whose.name} stars={rating} data-testid="my-rating" />}
            {mine?.rating && <Rated by="You" stars={mine.rating} data-testid="your-rating" />}
            {mine && (mine.mark || !mine.rating) && (
                <span data-testid="your-side" className="flex text-sm text-muted-foreground">
                    {mine.mark ? <MarkWords mark={mine.mark} /> : 'You tasted it'}
                </span>
            )}
        </>
    );
}

interface RowProps {
    bourbon: StashBourbon;
    whose: Whose;
    onPreview: (id: number) => void;
    children: ReactNode;
}

function Row({ bourbon, whose, onPreview, children }: RowProps) {
    const { id, name } = bourbon;
    const words = <span className="min-w-0 wrap-anywhere">{name}</span>;

    return (
        <li
            data-testid="shelf-row"
            onPointerEnter={() => onPreview(id)}
            onFocus={() => onPreview(id)}
            className="flex items-center gap-3 border-b px-3.5 py-2 last:border-b-0"
        >
            <StashPicture bourbon={bourbon} className="h-16 w-10 shrink-0" />
            <div className="min-w-0 flex-1">
                {whose.preview ? (
                    <p className="flex min-h-11 items-center font-medium">{words}</p>
                ) : (
                    <Link
                        href={`/catalog/${id}`}
                        className="inline-flex min-h-11 max-w-full items-center font-medium underline"
                    >
                        {words}
                    </Link>
                )}
                {children}
                <BothSides bourbon={bourbon} whose={whose} />
            </div>
        </li>
    );
}

interface FriendListProps {
    bourbons: StashBourbon[];
    stoppers: Stoppers;
    whose: Whose;
    onPreview: (id: number) => void;
}

/** What a friend owns or tasted, as a list. Nothing in it changes anything. */
export function FriendList({ bourbons, stoppers, whose, onPreview }: FriendListProps) {
    return (
        <ul data-testid="shelf" className="mt-3 rounded-lg border-2 bg-panel">
            {bourbons.map((bourbon) => {
                const bottles = describeBottles(bourbon);
                const stopperCount = bourbon.has_stopper_letter && countStoppers(stoppers);

                return (
                    <Row key={bourbon.id} bourbon={bourbon} whose={whose} onPreview={onPreview}>
                        {bottles && (
                            <p data-testid="bottle-counts" className="text-sm text-muted-foreground">
                                {bottles}
                            </p>
                        )}
                        {stopperCount && (
                            <p data-testid="stopper-count" className="text-sm text-muted-foreground">
                                Stoppers: {stopperCount}
                            </p>
                        )}
                    </Row>
                );
            })}
        </ul>
    );
}

/** What a friend is looking for. */
export function FriendWishlist({ bourbons, whose, onPreview }: Omit<FriendListProps, 'stoppers'>) {
    return (
        <section aria-labelledby="looking-for" className="mt-3">
            <h2 id="looking-for" className="text-lg font-medium wrap-anywhere">
                {whose.name} is looking for
            </h2>
            <ul data-testid="shelf" className="mt-3 rounded-lg border-2 bg-panel">
                {bourbons.map((bourbon) => (
                    <Row key={bourbon.id} bourbon={bourbon} whose={whose} onPreview={onPreview}>
                        {bourbon.availability && (
                            <p className="text-sm">
                                <Rarity availability={bourbon.availability} />
                            </p>
                        )}
                    </Row>
                ))}
            </ul>
        </section>
    );
}
