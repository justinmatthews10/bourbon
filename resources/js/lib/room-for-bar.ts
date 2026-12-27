import { useLayoutEffect, type RefObject } from 'react';

const GAP_PX = 16;
const bars = new Set<HTMLElement>();

function makeRoom() {
    const tallest = Math.max(0, ...[...bars].map((bar) => bar.offsetHeight));
    const { style } = document.documentElement;
    style.scrollPaddingTop = tallest ? `${tallest + GAP_PX}px` : '';
    // For what sticks to the top itself.
    style.setProperty('--bar-room', style.scrollPaddingTop);
}

/** While a message sticks to the top of the screen, whatever gets focus scrolls to below it, not behind it. */
export function useRoomForBar(bar: RefObject<HTMLElement | null>, shown: boolean) {
    useLayoutEffect(() => {
        const element = bar.current;
        if (!shown || !element) return;
        bars.add(element);
        makeRoom();
        // It gets taller when its text wraps.
        const observer = new ResizeObserver(makeRoom);
        observer.observe(element);

        return () => {
            observer.disconnect();
            bars.delete(element);
            makeRoom();
        };
    }, [bar, shown]);
}
