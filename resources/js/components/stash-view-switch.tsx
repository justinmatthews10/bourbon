import type { StashView } from '@/lib/stash-view';

const views = [
    ['grid', 'Grid'],
    ['list', 'List'],
] as const;

export function StashViewSwitch({ view, onChoose }: { view: StashView; onChoose: (view: StashView) => void }) {
    return (
        <div role="group" aria-label="View" className="flex shrink-0 rounded-md border bg-background">
            {views.map(([value, label]) => (
                <button
                    key={value}
                    type="button"
                    aria-pressed={view === value}
                    onClick={() => onChoose(value)}
                    className="h-[2.625rem] min-w-11 rounded-[calc(var(--radius-md)-1px)] px-3 text-sm outline-none focus-visible:ring-[3px] focus-visible:ring-ring aria-pressed:bg-primary aria-pressed:font-medium aria-pressed:text-primary-foreground"
                >
                    {label}
                </button>
            ))}
        </div>
    );
}
