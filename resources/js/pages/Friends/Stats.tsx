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

/** The server sends no more flavors and distilleries than this. */
const MOST_BARS = 8;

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

function Charts({ stats: { flavors, styles, rarities, distilleries } }: { stats: FriendStats }) {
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

    return (
        <div className="mt-4 grid gap-4 lg:grid-cols-2">
            <Card
                id="flavors"
                title="Flavors they rate highest"
                subtitle={`Whiskeys with 4 stars or more${flavors.length === MOST_BARS ? `, first ${MOST_BARS} flavors` : ''}`}
            >
                {flavors.length > 0 ? (
                    <Bars name="Whiskeys by flavor" bars={flavors} />
                ) : (
                    <p data-testid="empty">No flavors on those yet.</p>
                )}
            </Card>
            <Card id="styles" title="Styles" subtitle="A whiskey can be in several">
                <Bars name="Whiskeys by style" bars={namedStyles} />
            </Card>
            <Card id="rarity" title="Rarity">
                <Bars name="Whiskeys by rarity" bars={namedRarities} />
            </Card>
            <Card
                id="distilleries"
                title="Distilleries"
                subtitle={distilleries.length === MOST_BARS ? `The first ${MOST_BARS}` : undefined}
            >
                <Bars name="Whiskeys by distillery" bars={distilleries} />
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
