import { Link } from '@inertiajs/react';
import type { ReactNode } from 'react';

import { AddToWishlist } from '@/components/add-to-wishlist';
import { Card } from '@/components/charts/chart-card';
import { FriendHeader } from '@/components/friend-header';
import { FriendWhiskey } from '@/components/friend-whiskey';
import { describeStars, Stars } from '@/components/stars';
import { AppLayout } from '@/layouts/app-layout';
import { firstName, firstNamePossessive } from '@/lib/friends';
import { describeBottles } from '@/lib/shelf';
import { cn } from '@/lib/utils';
import type { BothRated, FriendProfile, Some, TogetherProps } from '@/types/friends';

interface ListProps<Item> {
    id: string;
    title: string;
    subtitle?: string;
    list: Some<Item>;
    /** Instead of the list when there's nothing in it. */
    empty: string;
    children: (whiskeys: Item[]) => ReactNode;
}

function List<Item>({ id, title, subtitle, list: { whiskeys, more }, empty, children }: ListProps<Item>) {
    const isEmpty = whiskeys.length === 0;

    return (
        <Card id={id} title={title} subtitle={isEmpty ? undefined : subtitle}>
            {isEmpty ? (
                <p data-testid="empty" className="text-muted-foreground">
                    {empty}
                </p>
            ) : (
                children(whiskeys)
            )}
            {more > 0 && (
                <p data-testid="more" className="text-sm text-muted-foreground">
                    And {more} more.
                </p>
            )}
        </Card>
    );
}

function StarsLine({ stars }: { stars: string }) {
    return (
        <span data-testid="stars" className="inline-flex items-center gap-1.5">
            <Stars stars={Number(stars)} />
            <span aria-hidden="true">{stars}</span>
            <span className="sr-only">{describeStars(stars)}</span>
        </span>
    );
}

const bottles = ({ sealed, open }: { sealed: number; open: number }) => describeBottles({ sealed, open, finished: 0 });

function RatingCell({ stars, isHigher }: { stars: string; isHigher: boolean }) {
    return (
        <td className={cn('py-1 pl-3 text-right whitespace-nowrap', isHigher && 'font-medium')}>
            <span aria-hidden="true">
                {stars} <span className="text-gold">★</span>
            </span>
            <span className="sr-only">{describeStars(stars)}</span>
        </td>
    );
}

function RatingsTable({ whiskeys, name, labelledBy }: { whiskeys: BothRated[]; name: string; labelledBy: string }) {
    return (
        <table aria-labelledby={labelledBy} className="w-full text-left">
            <thead>
                <tr className="border-b text-sm text-muted-foreground">
                    <th scope="col" className="pb-2 font-normal">
                        Whiskey
                    </th>
                    <th scope="col" className="pb-2 pl-3 text-right font-normal">
                        You
                    </th>
                    <th scope="col" className="max-w-24 pb-2 pl-3 text-right font-normal wrap-anywhere">
                        {name}
                    </th>
                </tr>
            </thead>
            <tbody>
                {whiskeys.map(({ product, mine, theirs }) => (
                    <tr key={product.id} data-testid="both-rated-row" className="border-b last:border-b-0">
                        <th scope="row" className="font-normal">
                            <Link
                                href={`/catalog/${product.id}`}
                                className="inline-flex min-h-11 items-center py-1 underline"
                            >
                                <span className="min-w-0 wrap-anywhere">{product.name}</span>
                            </Link>
                        </th>
                        <RatingCell stars={mine} isHigher={Number(mine) > Number(theirs)} />
                        <RatingCell stars={theirs} isHigher={Number(theirs) > Number(mine)} />
                    </tr>
                ))}
            </tbody>
        </table>
    );
}

/** "stash", "wishlist" or "stash and wishlist". Empty when they share both. */
const keptPrivate = ({ stash, wishlist }: FriendProfile['shares']) =>
    [!stash && 'stash', !wishlist && 'wishlist'].filter(Boolean).join(' and ');

/** What the two have for each other (story 8.11). */
export default function FriendsTogether({
    profile,
    you_want: youWant,
    they_want: theyWant,
    both_rated: bothRated,
    favorites,
}: TogetherProps) {
    const { friend, shares } = profile;
    const name = firstName(friend.name);
    const isPrivate = keptPrivate(shares);

    return (
        <AppLayout title={`You and ${friend.name}`}>
            <FriendHeader profile={profile} part="together" />
            {isPrivate && (
                <p data-testid="kept-private" className="mt-4 wrap-anywhere text-muted-foreground">
                    {name} keeps their {isPrivate} private.
                </p>
            )}
            <div className="mt-4 grid grid-cols-[repeat(auto-fill,minmax(min(100%,20rem),1fr))] items-start gap-4 wrap-anywhere">
                {(youWant || theyWant) && (
                    <div className="grid gap-4">
                        {youWant && (
                            <List
                                id="you-want"
                                title={`${name} has, you want`}
                                list={youWant}
                                empty={`${name} has nothing from your wishlist right now.`}
                            >
                                {(whiskeys) => (
                                    <ul className="-my-2">
                                        {whiskeys.map(({ product, stars, ...counts }) => (
                                            <FriendWhiskey
                                                key={product.id}
                                                product={product}
                                                data-testid="you-want-row"
                                            >
                                                <p className="flex flex-wrap items-center gap-x-2 text-sm">
                                                    {bottles(counts)}
                                                    {stars && <StarsLine stars={stars} />}
                                                </p>
                                            </FriendWhiskey>
                                        ))}
                                    </ul>
                                )}
                            </List>
                        )}
                        {theyWant && (
                            <List
                                id="they-want"
                                title={`You have, ${name} wants`}
                                list={theyWant}
                                empty={`You have nothing from ${firstNamePossessive(friend.name)} wishlist right now.`}
                            >
                                {(whiskeys) => (
                                    <ul className="-my-2">
                                        {whiskeys.map(({ product, ...counts }) => (
                                            <FriendWhiskey
                                                key={product.id}
                                                product={product}
                                                data-testid="they-want-row"
                                            >
                                                <p className="text-sm text-muted-foreground">
                                                    Yours: {bottles(counts)}
                                                </p>
                                            </FriendWhiskey>
                                        ))}
                                    </ul>
                                )}
                            </List>
                        )}
                    </div>
                )}
                {bothRated && (
                    <List
                        id="both-rated"
                        title="You both rated"
                        subtitle="Furthest apart first"
                        list={bothRated}
                        empty="There’s no whiskey you both rated yet."
                    >
                        {(whiskeys) => <RatingsTable whiskeys={whiskeys} name={name} labelledBy="both-rated" />}
                    </List>
                )}
                {favorites && (
                    <List
                        id="favorites"
                        title={`${firstNamePossessive(friend.name)} favorites, new to you`}
                        list={favorites}
                        empty={`Nothing ${name} gave 4 stars or more is new to you right now.`}
                    >
                        {(whiskeys) => (
                            <ul className="-my-2">
                                {whiskeys.map(({ product, stars }) => (
                                    <FriendWhiskey
                                        key={product.id}
                                        product={product}
                                        action={<AddToWishlist product={product} iconOnly />}
                                        data-testid="favorite-row"
                                    >
                                        <p className="text-sm">
                                            <StarsLine stars={stars} />
                                        </p>
                                    </FriendWhiskey>
                                ))}
                            </ul>
                        )}
                    </List>
                )}
            </div>
        </AppLayout>
    );
}
