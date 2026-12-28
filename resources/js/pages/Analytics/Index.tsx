import { BottleLifeChart } from '@/components/charts/bottle-life';
import { FlavorsChart } from '@/components/charts/flavors';
import { PriceAndRatingChart } from '@/components/charts/price-and-rating';
import { ProofChart } from '@/components/charts/proof';
import { SpendingChart } from '@/components/charts/spending';
import { StyleMixChart } from '@/components/charts/style-mix';
import { SummaryTiles } from '@/components/charts/summary-tiles';
import { AppLayout } from '@/layouts/app-layout';
import type { AnalyticsProps } from '@/types/analytics';

export default function AnalyticsIndex(props: AnalyticsProps) {
    return (
        <AppLayout title="Your stats">
            <div className="mx-auto grid max-w-[720px] gap-4 lg:max-w-none">
                <h1 className="border-b-2 pb-2 font-display text-2xl font-medium">Your stats</h1>
                <SummaryTiles summary={props.summary} />
                <div className="grid gap-4 lg:grid-cols-2">
                    <SpendingChart spending={props.spending} />
                    <PriceAndRatingChart priceAndRating={props.price_and_rating} />
                    <FlavorsChart flavors={props.flavors} />
                    <BottleLifeChart bottleLife={props.bottle_life} />
                    <ProofChart proof={props.proof} />
                    <StyleMixChart styles={props.styles} />
                </div>
            </div>
        </AppLayout>
    );
}
