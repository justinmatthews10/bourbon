import { Link } from '@inertiajs/react';
import { useId } from 'react';

import { Rarity, rarityColor } from '@/components/rarity';
import { StashActions } from '@/components/stash-actions';
import { YourSide } from '@/components/stash-list';
import { StashPicture } from '@/components/stash-picture';
import { describeStars } from '@/components/stars';
import { MINE, type StashBourbon, type Whose } from '@/lib/stash';
import { cn } from '@/lib/utils';

interface WishlistProps {
    bourbons: StashBourbon[];
    whose?: Whose;
    onPreview: (id: number) => void;
}

/** What the person is looking for, as a list of things to find. */
export function Wishlist({ bourbons, whose = MINE, onPreview }: WishlistProps) {
    const heading = useId();

    return (
        <section aria-labelledby={heading} className="mt-4 rounded-lg border-2 bg-panel">
            <h2 id={heading} className="border-b-2 px-4 py-3 font-display text-lg font-medium tracking-wide">
                Looking for
            </h2>
            <ul data-testid="shelf">
                {bourbons.map((bourbon) => (
                    <li
                        key={bourbon.id}
                        data-testid="shelf-row"
                        onPointerEnter={() => onPreview(bourbon.id)}
                        onFocus={() => onPreview(bourbon.id)}
                        className="flex flex-wrap items-center justify-between gap-x-4 gap-y-2 border-b p-4 last:border-b-0"
                    >
                        <div className="flex min-w-0 grow basis-60 items-center gap-3">
                            <StashPicture bourbon={bourbon} className="h-16 w-12 shrink-0" />
                            <div className="min-w-0">
                                <Link
                                    href={`/catalog/${bourbon.id}`}
                                    className={cn(
                                        'inline-flex min-h-11 max-w-full items-center font-display font-medium underline',
                                        bourbon.availability && rarityColor(bourbon.availability),
                                    )}
                                >
                                    <span className="min-w-0 wrap-anywhere">{bourbon.name}</span>
                                </Link>
                                <p className="text-sm text-muted-foreground">
                                    {bourbon.availability && (
                                        <>
                                            <Rarity availability={bourbon.availability} /> ·{' '}
                                        </>
                                    )}
                                    {bourbon.proof} proof · <span className="whitespace-nowrap">0 / 1 found</span>
                                </p>
                                {bourbon.my_rating && (
                                    <p data-testid="my-rating" className="text-sm">
                                        {whose.theirs ? 'Their' : 'Your'} rating: {describeStars(bourbon.my_rating)}
                                    </p>
                                )}
                                <YourSide bourbon={bourbon} />
                            </div>
                        </div>
                        {!whose.theirs && <StashActions bourbon={bourbon} />}
                    </li>
                ))}
            </ul>
        </section>
    );
}
