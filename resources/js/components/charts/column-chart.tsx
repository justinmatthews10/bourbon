import { MarkTooltip } from '@/components/charts/mark-tooltip';
import { useMarks } from '@/lib/use-marks';
import { cn } from '@/lib/utils';

export interface Column {
    /** Below it. Keep it short: a phone has room for about 40 pixels with 6 columns. */
    tick: string;
    /** In full, for the tooltip and screen readers: "March 2026". */
    name: string;
    /** How high it is, on the same scale as the others. */
    size: number;
    /** What the size stands for, in words: "$120, 2 bottles". */
    value: string;
    /** Always written above it, if it deserves that. */
    label?: string;
}

interface ColumnChartProps {
    /** What it shows, for screen readers. */
    name: string;
    columns: Column[];
    /** The one that stands out, by its place, with the rest in gray. Without one, all have the main color. */
    accent?: number | null;
}

/** Columns in their own order, such as months or ranges. Say in words what the accent means. */
export function ColumnChart({ name, columns, accent = null }: ColumnChartProps) {
    const { active, chart, mark } = useMarks(columns.length, accent ?? 0);
    const highest = Math.max(...columns.map(({ size }) => size));
    const isCrowded = columns.length > 8;
    const middle = (place: number) => ((place + 0.5) / columns.length) * 100;
    // Centered, except that a label wider than its narrow column moves inward near an edge, as the tooltip does.
    const isNearEdge = (place: number) => isCrowded && (place < 2 || place >= columns.length - 2);
    const labelAt = (place: number) => (isNearEdge(place) ? middle(place) : 50);

    return (
        <div
            {...chart}
            aria-label={name}
            aria-orientation="horizontal"
            className="relative flex rounded-sm focus-visible:outline-2 focus-visible:outline-offset-4 focus-visible:outline-ring"
        >
            {columns.map((column, place) => (
                <div key={column.name} className="group relative flex min-w-0 flex-1 flex-col">
                    {/* Over the drawing instead of around it: its name says in full what the drawing says in short. */}
                    <div
                        {...mark(place)}
                        aria-label={`${column.name}: ${column.value}`}
                        className="absolute inset-0 z-1 scroll-mt-20"
                    />
                    <span aria-hidden="true" className="flex h-44 flex-col items-center justify-end border-b pt-6">
                        {column.label && (
                            <span
                                style={{ left: `${labelAt(place)}%`, transform: `translateX(-${labelAt(place)}%)` }}
                                className="relative mb-0.5 shrink-0 self-start text-sm font-medium whitespace-nowrap"
                            >
                                {column.label}
                            </span>
                        )}
                        {column.size > 0 && (
                            <span
                                data-testid="bar"
                                style={{ height: `${(column.size / highest) * 100}%` }}
                                className={cn(
                                    'min-h-0.5 w-3/5 max-w-6 shrink-0 rounded-t-sm outline-offset-1 outline-foreground group-has-aria-selected:outline-2 forced-colors:bg-[CanvasText]',
                                    accent === null || accent === place ? 'bg-primary' : 'bg-chart-context',
                                )}
                            />
                        )}
                    </span>
                    <span
                        aria-hidden="true"
                        className={cn(
                            'px-1 pt-1 text-center text-xs leading-tight text-muted-foreground',
                            // Room for every second one only.
                            isCrowded && 'px-0',
                            isCrowded && place % 2 === 0 && 'max-sm:invisible',
                        )}
                    >
                        {column.tick}
                    </span>
                </div>
            ))}
            {active !== null && (
                <MarkTooltip at={middle(active)} value={columns[active].value} label={columns[active].name} />
            )}
        </div>
    );
}
