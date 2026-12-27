import { cn } from '@/lib/utils';

const outline = 'm12 2.5 2.9 6.1 6.6.9-4.8 4.6 1.2 6.6L12 17.5l-5.9 3.2 1.2-6.6L2.5 9.5l6.6-.9z';

function Star({ filled, className }: { filled: boolean; className?: string }) {
    return (
        <svg
            viewBox="0 0 24 24"
            fill={filled ? 'currentColor' : 'none'}
            stroke="currentColor"
            strokeWidth="1.5"
            strokeLinejoin="round"
            className={cn('block', className)}
        >
            <path d={outline} />
        </svg>
    );
}

/** Only the picture. Put the number next to it in words: `describeStars`. */
export function Stars({ stars, className = 'size-4' }: { stars: number; className?: string }) {
    return (
        <span aria-hidden="true" className="inline-flex shrink-0 text-gold">
            {[1, 2, 3, 4, 5].map((star) => (
                <span key={star} className="relative">
                    <Star filled={stars >= star} className={className} />
                    {stars === star - 0.5 && (
                        <span className="absolute inset-y-0 left-0 w-1/2 overflow-hidden">
                            <Star filled className={className} />
                        </span>
                    )}
                </span>
            ))}
        </span>
    );
}

export const describeStars = (stars: string | number) => `${stars} of 5 stars`;
