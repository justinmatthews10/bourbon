import { EmptyChart } from '@/components/charts/chart-card';
import type { PriceAndRating } from '@/types/analytics';

export function PriceAndRatingChart({ priceAndRating }: { priceAndRating: PriceAndRating }) {
    if (priceAndRating.chart) return null;

    return (
        <EmptyChart
            id="price-and-rating"
            title="Rating and price paid"
            line="Rate and price 5 bourbons to see whether price matches your taste."
        />
    );
}
