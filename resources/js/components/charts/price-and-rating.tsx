import type { MouseEvent } from 'react';

import { ChartCard, EmptyChart } from '@/components/charts/chart-card';
import { MarkTooltip } from '@/components/charts/mark-tooltip';
import { count } from '@/lib/count';
import { money } from '@/lib/money';
import { useMarks } from '@/lib/use-marks';
import { cn } from '@/lib/utils';
import type { PriceAndRating, PricedAndRated } from '@/types/analytics';

const id = 'price-and-rating';
const title = 'Rating and price paid';
const MOST_STARS = 5;
const list = new Intl.ListFormat('en-US');
/** Short enough for five beside each other on a phone: "$250", "$20K". */
const tick = new Intl.NumberFormat('en-US', {
    style: 'currency',
    currency: 'USD',
    notation: 'compact',
    maximumFractionDigits: 1,
    trailingZeroDisplay: 'stripIfInteger',
});

const describe = ({ price, stars }: PricedAndRated) => `${money(price)}, ${count(Number(stars), 'star')}`;

/** Whiskeys whose dots are on exactly the same place, which is one mark. */
interface Spot {
    /** From the left and from the top, from 0 to 100. */
    x: number;
    y: number;
    names: string[];
    value: string;
}

/** Round amounts from $0 to the highest price or just above it. */
function priceTicks(highest: number) {
    const top = Math.max(highest, 10);
    const power = 10 ** Math.floor(Math.log10(top / 4));
    const step = [1, 2, 5, 10].map((times) => times * power).find((size) => size * 4 >= top)!;

    return Array.from({ length: Math.ceil(top / step) + 1 }, (_, place) => place * step);
}

function spotsOf(whiskeys: PricedAndRated[], highestTick: number) {
    const spots = new Map<string, Spot>();
    for (const whiskey of whiskeys) {
        const value = describe(whiskey);
        const spot = spots.get(value);
        if (spot) spot.names.push(whiskey.name);
        else
            spots.set(value, {
                x: (Number(whiskey.price) / highestTick) * 100,
                y: (1 - Number(whiskey.stars) / MOST_STARS) * 100,
                names: [whiskey.name],
                value,
            });
    }

    return [...spots.values()];
}

export function PriceAndRatingChart({ priceAndRating: { chart, not_counted } }: { priceAndRating: PriceAndRating }) {
    const note = not_counted > 0 && `Not counted: ${count(not_counted, 'rated whiskey')} without a price.`;
    if (!chart)
        return (
            <EmptyChart
                id={id}
                title={title}
                line="Rate and price 5 bourbons to see whether price matches your taste."
                note={note}
            />
        );

    const { whiskeys, best_buy } = chart;
    const best = whiskeys[best_buy];
    const isOnePrice = whiskeys[0].price === whiskeys[whiskeys.length - 1].price;

    return (
        <ChartCard
            id={id}
            title={title}
            summary={
                <span className="wrap-anywhere">
                    Your best buy is {best.name}: {describe(best)}. That's the most stars{' '}
                    {isOnePrice ? 'of all' : 'in the cheaper half'}.
                </span>
            }
            note={note}
            table={{
                head: ['Whiskey', 'Price paid', 'Your stars'],
                rows: whiskeys.map(({ name, price, stars }) => [name, money(price), String(Number(stars))]),
            }}
        >
            <Scatter whiskeys={whiskeys} best={best} />
        </ChartCard>
    );
}

/** Where a number of stars is, from the top. */
const fromTop = (stars: number) => (1 - stars / MOST_STARS) * 100;

interface Scale {
    ticks: number[];
    highestTick: number;
}

/** The best buy's label sits above the plot, so it's never on top of a dot, however long the name is. A line leads to its dot. */
function Scatter({ whiskeys, best }: { whiskeys: PricedAndRated[]; best: PricedAndRated }) {
    const ticks = priceTicks(Math.max(...whiskeys.map(({ price }) => Number(price))));
    const highestTick = ticks[ticks.length - 1];
    const spots = spotsOf(whiskeys, highestTick);
    const bestPlace = spots.findIndex(({ value }) => value === describe(best));
    const { x } = spots[bestPlace];

    return (
        <div className="grid grid-cols-[auto_auto_minmax(0,1fr)] gap-x-2 pr-4 text-xs text-muted-foreground">
            <p
                aria-hidden="true"
                data-testid="best-buy"
                style={{ left: `${x}%`, transform: `translateX(-${x}%)` }}
                className="relative col-start-3 mb-3 w-fit max-w-full text-sm leading-tight text-foreground"
            >
                <span className="block font-medium wrap-anywhere">{best.name}</span>
                {describe(best)}
            </p>
            <StarsAxis />
            <Plot spots={spots} bestPlace={bestPlace} scale={{ ticks, highestTick }} />
            <PriceAxis ticks={ticks} highestTick={highestTick} />
        </div>
    );
}

function StarsAxis() {
    return (
        <>
            <span
                aria-hidden="true"
                className="col-start-1 row-start-2 rotate-180 text-center [writing-mode:vertical-rl]"
            >
                Your average stars
            </span>
            <div aria-hidden="true" className="relative row-start-2 w-2">
                {[0, 1, 2, 3, 4, 5].map((stars) => (
                    <span
                        key={stars}
                        style={{ top: `${fromTop(stars)}%` }}
                        className="absolute right-0 -translate-y-1/2"
                    >
                        {stars}
                    </span>
                ))}
            </div>
        </>
    );
}

function PriceAxis({ ticks, highestTick }: Scale) {
    return (
        <>
            <div aria-hidden="true" className="relative col-start-3 mt-1 h-4">
                {ticks.map((price) => (
                    <span
                        key={price}
                        style={{ left: `${(price / highestTick) * 100}%` }}
                        className="absolute -translate-x-1/2"
                    >
                        {tick.format(price)}
                    </span>
                ))}
            </div>
            <span aria-hidden="true" className="col-start-3 mt-1 text-center">
                Average price paid
            </span>
        </>
    );
}

function GridLines({ ticks, highestTick }: Scale) {
    return (
        <>
            {[1, 2, 3, 4, 5].map((stars) => (
                <span
                    key={stars}
                    style={{ top: `${fromTop(stars)}%` }}
                    className="absolute inset-x-0 border-t border-slot"
                />
            ))}
            {ticks.slice(1).map((price) => (
                <span
                    key={price}
                    style={{ left: `${(price / highestTick) * 100}%` }}
                    className="absolute inset-y-0 border-l border-slot"
                />
            ))}
        </>
    );
}

/** The spot closest to the mouse or finger. */
function nearest(spots: Spot[], event: MouseEvent<HTMLElement>) {
    const plot = event.currentTarget.getBoundingClientRect();
    const distances = spots.map(({ x, y }) =>
        Math.hypot(
            plot.left + (x / 100) * plot.width - event.clientX,
            plot.top + (y / 100) * plot.height - event.clientY,
        ),
    );

    return distances.indexOf(Math.min(...distances));
}

function Plot({ spots, bestPlace, scale }: { spots: Spot[]; bestPlace: number; scale: Scale }) {
    const { active, show, hover, chart, mark } = useMarks(spots.length, bestPlace);
    const best = spots[bestPlace];

    return (
        <div
            {...chart}
            aria-label="Price paid and stars of each whiskey"
            onPointerMove={(event) => hover(event, nearest(spots, event))}
            onClick={(event) => {
                event.currentTarget.focus({ preventScroll: true });
                show(nearest(spots, event));
            }}
            className="relative row-start-2 h-56 border-b border-l focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring"
        >
            <GridLines {...scale} />
            <span
                style={{ left: `${best.x}%`, height: `calc(${best.y}% + 0.5rem)` }}
                className="absolute -top-2 -translate-x-1/2 border-l border-primary"
            />
            {spots.map(({ x, y, names, value }, place) => (
                <div
                    key={value}
                    {...mark(place)}
                    // The plot itself finds the nearest one: where dots crowd, the one on top isn't always that.
                    onPointerMove={undefined}
                    onClick={undefined}
                    aria-label={`${list.format(names)}: ${value}`}
                    style={{ left: `${x}%`, top: `${y}%` }}
                    className={cn(
                        'group absolute flex size-6 -translate-1/2 scroll-my-20 items-center justify-center',
                        place === bestPlace && 'z-1',
                        place === active && 'z-2',
                    )}
                >
                    <span
                        data-testid="dot"
                        className={cn(
                            'size-3 rounded-full ring-2 ring-panel outline-offset-2 outline-foreground group-aria-selected:outline-2 forced-colors:bg-[CanvasText]',
                            place === bestPlace ? 'bg-primary' : 'bg-chart-context',
                        )}
                    />
                </div>
            ))}
            {active !== null && (
                <div
                    style={{ top: `calc(${spots[active].y}% - 0.75rem)` }}
                    className="pointer-events-none absolute inset-x-0 z-10"
                >
                    <MarkTooltip
                        at={spots[active].x}
                        value={spots[active].value}
                        label={list.format(spots[active].names)}
                    />
                </div>
            )}
        </div>
    );
}
