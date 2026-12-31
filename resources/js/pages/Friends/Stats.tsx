import type { ReactNode } from 'react';

import { Card } from '@/components/charts/chart-card';
import { RankedBars } from '@/components/charts/ranked-bars';
import { FriendHeader } from '@/components/friend-header';
import { availabilities, Pips, rarityWord } from '@/components/rarity';
import { AppLayout } from '@/layouts/app-layout';
import { styleNames } from '@/lib/bourbon';
import { count } from '@/lib/count';
import { firstName } from '@/lib/friends';
import type { FriendStats, StatsProps } from '@/types/friends';

/** With fewer whiskeys there's nothing to tell from them yet. */
const ENOUGH = 3;

interface Bar {
    name: string;
    detail?: ReactNode;
    whiskeys: number;
}

function Bars({ name, bars }: { name: string; bars: Bar[] }) {
    return (
        <RankedBars
            name={name}
            bars={bars.map(({ whiskeys, ...bar }) => ({
                ...bar,
                size: whiskeys,
                label: String(whiskeys),
                value: count(whiskeys, 'whiskey'),
            }))}
        />
    );
}

function Note({ children }: { children: ReactNode }) {
    return (
        <p data-testid="note" className="text-sm text-muted-foreground">
            {children}
        </p>
    );
}

function Charts({ stats }: { stats: FriendStats }) {
    const { flavors, more_flavors: moreFlavors, styles, rarities } = stats;
    const { distilleries, more_distilleries: moreDistilleries, bought_in: boughtIn } = stats;
    const namedStyles = styles
        .map(({ style, whiskeys }) => ({ name: styleNames[style], whiskeys }))
        .sort((one, other) => other.whiskeys - one.whiskeys || one.name.localeCompare(other.name, 'en-US'));
    const namedRarities = availabilities
        .map((availability, place) => ({
            name: rarityWord(availability),
            detail: <Pips availability={availability} />,
            whiskeys: rarities[place],
        }))
        .filter(({ whiskeys }) => whiskeys > 0);
    const makers =
        boughtIn === null ? distilleries : [...distilleries, { name: 'Bought in or undisclosed', whiskeys: boughtIn }];

    return (
        <div className="mt-4 grid gap-4 lg:grid-cols-2">
            <Card id="flavors" title="Flavors they rate highest" subtitle="Whiskeys with 4 stars or more">
                {flavors.length > 0 ? (
                    <Bars name="Whiskeys by flavor" bars={flavors} />
                ) : (
                    <p data-testid="empty">No flavors on those yet.</p>
                )}
                {moreFlavors > 0 && <Note>And {count(moreFlavors, 'more flavor')}.</Note>}
            </Card>
            <Card id="styles" title="Styles" subtitle="A whiskey can be in several">
                <Bars name="Whiskeys by style" bars={namedStyles} />
            </Card>
            <Card id="rarity" title="Rarity">
                <Bars name="Whiskeys by rarity" bars={namedRarities} />
            </Card>
            <Card id="distilleries" title="Distilleries">
                <Bars name="Whiskeys by distillery" bars={makers} />
                {moreDistilleries > 0 && (
                    <Note>And {count(moreDistilleries, 'more distillery', 'more distilleries')}.</Note>
                )}
                {boughtIn !== null && <Note>Not ranked: bought in or undisclosed.</Note>}
            </Card>
        </div>
    );
}

/** What a friend's visible shelf says about their taste (story 8.12). */
export default function FriendsStats({ profile, stats }: StatsProps) {
    const { friend, counts } = profile;
    const name = firstName(friend.name);

    return (
        <AppLayout title={`${friend.name}: stats`}>
            <FriendHeader profile={profile} part="stats" />
            {!stats || !counts ? (
                <p data-testid="kept-private" className="mt-4 wrap-anywhere text-muted-foreground">
                    {name} keeps their stash private.
                </p>
            ) : counts.owned + counts.tasted < ENOUGH ? (
                <p data-testid="too-little" className="mt-4 rounded-lg border-2 bg-panel p-4 wrap-anywhere">
                    Too little to show yet. Stats start once {name} owns or tasted {ENOUGH} whiskeys.
                </p>
            ) : (
                <Charts stats={stats} />
            )}
        </AppLayout>
    );
}
