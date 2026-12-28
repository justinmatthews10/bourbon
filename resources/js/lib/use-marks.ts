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
    const [active, setActive] = React.useState<number | null>(null);
    /** Where the arrow keys go on from after Escape or leaving. */
    const [last, setLast] = React.useState(start);

    const show = (place: number) => {
        setActive(place);
        setLast(place);
    };

    // On a phone nothing loses focus when someone taps beside the chart.
    React.useEffect(() => {
        if (active === null) return;
        const close = (event: PointerEvent) => {
            if (!chart.current?.contains(event.target as Node)) setActive(null);
        };
        document.addEventListener('pointerdown', close);

        return () => document.removeEventListener('pointerdown', close);
    }, [active]);

    const onKeyDown = (event: React.KeyboardEvent) => {
        if (event.key === 'Escape') return setActive(null);
        if (event.altKey || event.ctrlKey || event.metaKey) return;
        const at = active ?? last;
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
        show(active === null ? at : Math.min(Math.max(next, 0), count - 1));
    };

    return {
        active,
        show,
        chart: {
            ref: chart,
            role: 'listbox',
            tabIndex: 0,
            'aria-activedescendant': active === null ? undefined : `${id}-${active}`,
            onKeyDown,
            // A tap or click says itself which one.
            onFocus: (event: React.FocusEvent) => {
                if (event.currentTarget.matches(':focus-visible')) show(last);
            },
            onBlur: () => setActive(null),
            // After a click it stays, so someone can move the mouse away and read on.
            onPointerLeave: () => {
                if (document.activeElement !== chart.current) setActive(null);
            },
        },
        mark: (place: number) => ({
            id: `${id}-${place}`,
            role: 'option',
            'aria-selected': active === place,
            onPointerMove: (event: React.PointerEvent) => {
                if (event.pointerType === 'mouse' && active !== place) show(place);
            },
            onClick: () => {
                chart.current?.focus({ preventScroll: true });
                show(place);
            },
        }),
    };
}
