import * as React from 'react';

/**
 * Lets people go through the marks of a chart one by one: with a mouse over them, by tapping one, or with the arrow keys
 * once the chart has focus. The chart is one stop for the Tab key, however many marks it has.
 *
 * Give `chart` to the element around the marks, and `mark(place)` to each. `active` is the one to show a tooltip for.
 */
export function useMarks(count: number, start = 0) {
    const id = React.useId();
    const chart = React.useRef<HTMLDivElement>(null);
    const [chosen, setActive] = React.useState<number | null>(null);
    /** Where the arrow keys go on from after Escape or leaving. */
    const [last, setLast] = React.useState(start);
    /** Closed with Escape while the mouse was on it, so it stays closed until the mouse goes elsewhere. */
    const dismissed = React.useRef<number | null>(null);
    // The page can refresh with fewer marks than before.
    const active = chosen !== null && chosen < count ? chosen : null;

    /** Where the mouse lay when the arrow keys were used last. `null` once it has moved. */
    const resting = React.useRef<{ at: string | null } | null>(null);

    const show = (place: number) => {
        dismissed.current = null;
        setActive(place);
        setLast(place);
    };

    /** By keyboard the mark can be off the screen, zoomed in for example. Its scroll margin leaves room for the tooltip. */
    const showByKey = (place: number) => {
        show(place);
        resting.current = { at: null };
        document.getElementById(`${id}-${place}`)?.scrollIntoView({ block: 'nearest' });
    };

    /** Safari also says the mouse moves when the page scrolls below it. That mustn't undo what the keyboard chose. */
    const isResting = ({ clientX, clientY }: React.PointerEvent) => {
        const at = `${clientX} ${clientY}`;
        if (!resting.current) return false;
        resting.current.at ??= at;
        if (resting.current.at === at) return true;
        resting.current = null;

        return false;
    };

    const hover = (event: React.PointerEvent, place: number) => {
        if (event.pointerType !== 'mouse' || isResting(event)) return;
        if (active !== place && dismissed.current !== place) show(place);
    };

    // On a phone nothing loses focus when someone taps beside the chart. With a mouse, the chart may not have focus at all.
    React.useEffect(() => {
        if (active === null) return;
        const close = (event: PointerEvent) => {
            if (!chart.current?.contains(event.target as Node)) setActive(null);
        };
        const closeByKey = (event: KeyboardEvent) => {
            if (event.key !== 'Escape') return;
            dismissed.current = active;
            setActive(null);
        };
        document.addEventListener('pointerdown', close);
        document.addEventListener('keydown', closeByKey);

        return () => {
            document.removeEventListener('pointerdown', close);
            document.removeEventListener('keydown', closeByKey);
        };
    }, [active]);

    const onKeyDown = (event: React.KeyboardEvent) => {
        if (event.altKey || event.ctrlKey || event.metaKey) return;
        const at = Math.min(active ?? last, count - 1);
        const next = {
            ArrowRight: at + 1,
            ArrowDown: at + 1,
            ArrowLeft: at - 1,
            ArrowUp: at - 1,
            Home: 0,
            End: count - 1,
        }[event.key];
        if (next === undefined) return;
        event.preventDefault();
        // The first arrow key only brings the tooltip back.
        const isArrow = event.key.startsWith('Arrow');
        showByKey(active === null && isArrow ? at : Math.min(Math.max(next, 0), count - 1));
    };

    return {
        active,
        show,
        hover,
        chart: {
            ref: chart,
            role: 'listbox',
            tabIndex: 0,
            'aria-activedescendant': active === null ? undefined : `${id}-${active}`,
            onKeyDown,
            // A tap or click says itself which one.
            onFocus: (event: React.FocusEvent) => {
                if (event.currentTarget.matches(':focus-visible')) showByKey(Math.min(last, count - 1));
            },
            onBlur: () => setActive(null),
            // After a click it stays, so someone can move the mouse away and read on.
            onPointerLeave: () => {
                dismissed.current = null;
                if (document.activeElement !== chart.current) setActive(null);
            },
        },
        mark: (place: number) => ({
            id: `${id}-${place}`,
            role: 'option',
            'aria-selected': active === place,
            onPointerMove: (event: React.PointerEvent) => hover(event, place),
            onClick: () => {
                chart.current?.focus({ preventScroll: true });
                show(place);
            },
        }),
    };
}
