interface MarkTooltipProps {
    /** How far along the chart the mark is, from 0 to 100. */
    at: number;
    value: string;
    /** What it's the value of. */
    label: string;
}

/**
 * Above the element it's in, which has to be `relative`. Near an edge it moves inward, so it never sticks out. It's hidden
 * from screen readers, because they read the mark itself, which says the same.
 */
export function MarkTooltip({ at, value, label }: MarkTooltipProps) {
    return (
        <div
            aria-hidden="true"
            data-testid="tooltip"
            style={{ left: `${at}%`, transform: `translateX(-${at}%)` }}
            className="pointer-events-none absolute bottom-full z-10 mb-1 w-max max-w-full rounded-md bg-tip px-3 py-2 text-sm text-tip-ink"
        >
            <p className="font-medium wrap-anywhere">{value}</p>
            <p className="wrap-anywhere">{label}</p>
        </div>
    );
}
