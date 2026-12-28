import { MarkTooltip } from '@/components/charts/mark-tooltip';
import { useMarks } from '@/lib/use-marks';
import { cn } from '@/lib/utils';

export interface RankedBar {
    name: string;
    /** How long it is, on the same scale as the others. */
    size: number;
    /** At its end: "57%". */
    label: string;
    /** What the size stands for, in words: "57%, 4 of 7 tastings". */
    value: string;
}

interface RankedBarsProps {
    /** What it shows, for screen readers. */
    name: string;
    /** The longest first. */
    bars: RankedBar[];
    /** The one that stands out, by its place, with the rest in gray. Without one, all have the main color. */
    accent?: number | null;
}

/** Bars from long to short, for things that have no order of their own. Say in words what the accent means. */
export function RankedBars({ name, bars, accent = null }: RankedBarsProps) {
    const { active, chart, mark } = useMarks(bars.length, accent ?? 0);
    const longest = Math.max(...bars.map(({ size }) => size));

    return (
        <div
            {...chart}
            aria-label={name}
            aria-orientation="vertical"
            className="rounded-sm focus-visible:outline-2 focus-visible:outline-offset-4 focus-visible:outline-ring"
        >
            {bars.map((bar, place) => (
                <div
                    key={bar.name}
                    className="group relative grid min-h-9 grid-cols-[minmax(0,2fr)_minmax(0,3fr)] items-center gap-3 py-0.5"
                >
                    {/* Over the drawing instead of around it: its name says in full what the drawing says in short. */}
                    <div
                        {...mark(place)}
                        aria-label={`${bar.name}: ${bar.value}`}
                        className="absolute inset-0 z-1 scroll-my-20"
                    />
                    <span aria-hidden="true" className="text-sm leading-tight wrap-anywhere">
                        {bar.name}
                    </span>
                    {/* The room on the right is for the label of the longest one. */}
                    <span aria-hidden="true" className="flex items-center gap-2 border-l py-1 pr-12">
                        <span
                            data-testid="bar"
                            style={{ width: `${(bar.size / longest) * 100}%` }}
                            className={cn(
                                'h-5 min-w-0.5 shrink-0 rounded-r-sm outline-offset-1 outline-foreground group-has-aria-selected:outline-2 forced-colors:bg-[CanvasText]',
                                accent === null || accent === place ? 'bg-primary' : 'bg-chart-context',
                            )}
                        />
                        <span className="text-sm font-medium">{bar.label}</span>
                    </span>
                    {active === place && <MarkTooltip at={100} value={bar.value} label={bar.name} />}
                </div>
            ))}
        </div>
    );
}
