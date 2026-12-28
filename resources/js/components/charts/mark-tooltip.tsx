interface MarkTooltipProps {
    /** How far along the chart the mark is, from 0 to 100. */
    at: number;
    value: string;
    /** What it's the value of. */
    label: string;
}

/**
 * Above the element it's in, which has to be `relative`. Near an edge it moves inward, so it never sticks out. It's hidden
 * from screen readers, because they read the mark itself, which says the same. The mouse can move onto it without closing
 * it or choosing the mark behind it, for people who zoom in to read. So there's no gap below it either. A
 * finger goes through it, to the mark behind.
 */
export function MarkTooltip({ at, value, label }: MarkTooltipProps) {
    return (
        <div
            aria-hidden="true"
            data-testid="tooltip"
            onPointerMove={(event) => event.stopPropagation()}
            onClick={(event) => event.stopPropagation()}
            style={{ left: `${at}%`, transform: `translateX(-${at}%)` }}
            className="pointer-events-none absolute bottom-full z-10 w-max max-w-full pb-1 text-sm text-tip-ink pointer-fine:pointer-events-auto"
        >
            <div className="rounded-md bg-tip px-3 py-2">
                <p className="font-medium wrap-anywhere">{value}</p>
                <p className="wrap-anywhere">{label}</p>
            </div>
        </div>
    );
}
