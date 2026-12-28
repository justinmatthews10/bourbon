import * as React from 'react';

import { describeStars, Stars } from '@/components/stars';
import { Button } from '@/components/ui/button';

const MOST = 5;
const STEP = 0.5;
const DRAG_STARTS_AT_PX = 8;

interface StarRatingProps extends React.ComponentProps<'input'> {
    id: string;
    name: string;
    defaultValue?: string;
    onChoose?: () => void;
}

/**
 * Half a star to 5. Tap or slide over the stars, use the two buttons, or the arrow keys. Underneath is the browser's own
 * slider, which is what the form sends and what screen readers use. It's 0 until something is chosen.
 */
export function StarRating({ defaultValue = '0', onChoose, ...control }: StarRatingProps) {
    const [stars, setStars] = React.useState(Number(defaultValue));
    const slider = React.useRef<HTMLInputElement>(null);
    const pressedAt = React.useRef<number>(undefined);
    const words = stars === 0 ? 'Not rated yet' : describeStars(stars);

    function rate(chosen: number) {
        setStars(chosen);
        onChoose?.();
    }

    function choose(event: React.MouseEvent) {
        const { left, width } = event.currentTarget.getBoundingClientRect();
        const halves = Math.ceil(((event.clientX - left) / width) * MOST * 2);
        rate(Math.min(Math.max(halves, 1), MOST * 2) / 2);
    }

    const step = (by: number) => rate(Math.min(Math.max(stars + by, STEP), MOST));

    return (
        <div className="grid justify-items-start gap-2">
            {/* The slider inside does all of this for the keyboard. Moving up or down still scrolls the page. */}
            <div
                data-testid="stars"
                onClick={(event) => {
                    choose(event);
                    slider.current?.focus({ preventScroll: true });
                }}
                onPointerDown={(event) => (pressedAt.current = event.clientX)}
                onPointerMove={(event) => {
                    const start = pressedAt.current;
                    if (event.buttons === 1 && start && Math.abs(event.clientX - start) > DRAG_STARTS_AT_PX) {
                        event.currentTarget.setPointerCapture(event.pointerId);
                        choose(event);
                    }
                }}
                className="relative cursor-pointer touch-pan-y rounded-md py-1 select-none has-focus-visible:ring-[3px] has-focus-visible:ring-ring"
            >
                <Stars stars={stars} className="size-11" />
                <input
                    {...control}
                    ref={slider}
                    type="range"
                    min={0}
                    max={MOST}
                    step={STEP}
                    value={stars}
                    data-start={Number(defaultValue)}
                    aria-valuetext={words}
                    onChange={(event) => rate(Number(event.target.value))}
                    className="pointer-events-none absolute inset-0 size-full opacity-0"
                />
            </div>
            <div className="flex items-center gap-2">
                <Button
                    type="button"
                    variant="outline"
                    size="touch"
                    aria-label="Half a star less"
                    disabled={stars <= STEP}
                    onClick={() => step(-STEP)}
                >
                    −½
                </Button>
                <output htmlFor={control.id} data-testid="stars-chosen" className="min-w-28 text-center">
                    {words}
                </output>
                <Button
                    type="button"
                    variant="outline"
                    size="touch"
                    aria-label="Half a star more"
                    disabled={stars >= MOST}
                    onClick={() => step(STEP)}
                >
                    +½
                </Button>
            </div>
        </div>
    );
}
