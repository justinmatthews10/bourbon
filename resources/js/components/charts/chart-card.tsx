import type { ReactNode } from 'react';

export interface ChartTable {
    /** The first one is about the first cell of each row, which names the row. */
    head: string[];
    /** The same words and numbers as in the chart. */
    rows: string[][];
}

interface CardProps {
    /** For the heading's address and the tests. */
    id: string;
    title: string;
    /** What it counts or how it's sorted, if the title doesn't say. */
    subtitle?: string;
    children: ReactNode;
}

/** By itself for what needs no summary: the page around it says what it's about. */
export function Card({ id, title, subtitle, children }: CardProps) {
    return (
        <section
            aria-labelledby={id}
            data-testid={id}
            className="flex min-w-0 flex-col gap-3 rounded-lg border-2 bg-panel p-4"
        >
            <div>
                <h2 id={id} className="text-lg font-medium">
                    {title}
                </h2>
                {subtitle && <p className="text-sm text-muted-foreground">{subtitle}</p>}
            </div>
            {children}
        </section>
    );
}

function Note({ children }: { children: ReactNode }) {
    return (
        <p data-testid="note" className="text-sm text-muted-foreground">
            {children}
        </p>
    );
}

function Table({ title, table: { head, rows } }: { title: string; table: ChartTable }) {
    return (
        <details className="mt-auto">
            <summary className="inline-flex min-h-11 cursor-pointer items-center underline">Show as table</summary>
            <table className="w-full text-left text-sm">
                <caption className="sr-only">{title}</caption>
                <thead>
                    <tr className="border-b">
                        {head.map((name, column) => (
                            <th key={name} scope="col" className={column ? 'py-2 pl-3 text-right' : 'py-2'}>
                                {name}
                            </th>
                        ))}
                    </tr>
                </thead>
                <tbody>
                    {rows.map(([name, ...cells], row) => (
                        // Two rows can have the same name, and rows never change places.
                        <tr key={row} className="border-b border-slot last:border-b-0">
                            <th scope="row" className="py-2 font-normal wrap-anywhere">
                                {name}
                            </th>
                            {cells.map((cell, column) => (
                                <td key={column} className="py-2 pl-3 text-right">
                                    {cell}
                                </td>
                            ))}
                        </tr>
                    ))}
                </tbody>
            </table>
        </details>
    );
}

interface ChartCardProps extends CardProps {
    /** What the chart says, in one line. */
    summary: ReactNode;
    /** What isn't counted, if anything. */
    note?: ReactNode;
    table: ChartTable;
}

export function ChartCard({ id, title, summary, note, table, children }: ChartCardProps) {
    return (
        <Card id={id} title={title}>
            <p data-testid="summary-line">{summary}</p>
            {children}
            {note && <Note>{note}</Note>}
            <Table title={title} table={table} />
        </Card>
    );
}

interface ListCardProps extends CardProps {
    /** What the list says, in one line. */
    summary: string;
    /** That there are more, if so. */
    note?: ReactNode;
}

/** For a list instead of a chart. It says everything in words, so it needs no table. */
export function ListCard({ id, title, summary, note, children }: ListCardProps) {
    return (
        <Card id={id} title={title}>
            <p data-testid="summary-line">{summary}</p>
            {children}
            {note && <Note>{note}</Note>}
        </Card>
    );
}

interface EmptyChartProps extends Omit<CardProps, 'children'> {
    /** What to add to get the chart. */
    line: string;
    /** Why something that's there doesn't count, if anything. */
    note?: ReactNode;
    children?: ReactNode;
}

/** In place of a chart with too little to draw. */
export function EmptyChart({ id, title, line, note, children }: EmptyChartProps) {
    return (
        <Card id={id} title={title}>
            <p data-testid="empty">{line}</p>
            {note && <Note>{note}</Note>}
            {children}
        </Card>
    );
}
