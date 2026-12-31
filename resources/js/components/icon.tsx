import { cn } from '@/lib/utils';

const drawings = {
    back: 'M15 5l-7 7 7 7',
    next: 'M9 5l7 7-7 7',
    more: 'M5 12h.01M12 12h.01M19 12h.01',
    bookmark: 'M7 3h10v18l-5-4-5 4z',
    tick: 'M5 12.5l4.5 4.5L19 7.5',
    eye: 'M2 12s3.5-7 10-7 10 7 10 7-3.5 7-10 7S2 12 2 12zM12 15a3 3 0 1 0 0-6 3 3 0 0 0 0 6z',
    settings:
        'M4 7h9M17 7h3M4 17h3M11 17h9M15 9.5a2.5 2.5 0 1 0 0-5 2.5 2.5 0 0 0 0 5zM9 19.5a2.5 2.5 0 1 0 0-5 2.5 2.5 0 0 0 0 5z',
};

interface IconProps {
    name: keyof typeof drawings;
    filled?: boolean;
    /** How thick its lines are. */
    stroke?: number;
    /** With its size. */
    className?: string;
}

/** Only the picture. Say what it means beside it, or on the button around it. */
export function Icon({ name, filled = false, stroke = 1.8, className = 'size-5' }: IconProps) {
    return (
        <svg
            aria-hidden="true"
            viewBox="0 0 24 24"
            fill={filled ? 'currentColor' : 'none'}
            stroke="currentColor"
            strokeWidth={stroke}
            strokeLinecap="round"
            strokeLinejoin="round"
            className={cn('block shrink-0', className)}
        >
            <path d={drawings[name]} />
        </svg>
    );
}

/** A button or link that's only an icon: 44px, with its words in `aria-label`. */
export const iconButton =
    'inline-flex size-11 shrink-0 items-center justify-center rounded-md outline-none hover:bg-slot focus-visible:ring-[3px] focus-visible:ring-ring';
