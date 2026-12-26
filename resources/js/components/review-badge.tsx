import type { Product } from '@/types';

/** On the person's own suggestions, which nobody else can see. */
export function ReviewBadge({ review }: { review: NonNullable<Product['review']> }) {
    return (
        <span data-testid="review" className="inline-block rounded-md border px-2 py-0.5 text-sm">
            {review === 'pending' ? 'Pending review' : 'Not added to the catalog'}
        </span>
    );
}
