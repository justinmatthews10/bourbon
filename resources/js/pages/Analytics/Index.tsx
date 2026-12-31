import { BestStylesChart } from '@/components/charts/best-styles';
import { BuyAgainList } from '@/components/charts/buy-again';
import { DistilleriesChart } from '@/components/charts/distilleries';
import { FlavorsChart } from '@/components/charts/flavors';
import { NotTriedList } from '@/components/charts/not-tried';
import { PriceAndRatingChart } from '@/components/charts/price-and-rating';
import { ProofChart } from '@/components/charts/proof';
import { RarityMixChart } from '@/components/charts/rarity-mix';
import { StyleMixChart } from '@/components/charts/style-mix';
import { SummaryTiles } from '@/components/charts/summary-tiles';
import { AppLayout } from '@/layouts/app-layout';
import type { AnalyticsProps } from '@/types/analytics';

export default function AnalyticsIndex(props: AnalyticsProps) {
    return (
        <AppLayout title="Your stats">
            <div className="mx-auto grid max-w-[720px] gap-4 lg:max-w-none">
                <h1 className="border-b-2 pb-2 font-display text-2xl font-medium">Your stats</h1>
                <SummaryTiles summary={props.summary} atStorePrices={props.at_store_prices} />
                <div className="grid gap-4 lg:grid-cols-2">
                    <BuyAgainList buyAgain={props.buy_again} whiskeys={props.whiskeys} />
                    <NotTriedList notTried={props.not_tried} whiskeys={props.whiskeys} />
                    <DistilleriesChart distilleries={props.distilleries} />
                    <StyleMixChart styles={props.styles} />
                    <BestStylesChart styles={props.best_styles} />
                    <RarityMixChart rarities={props.rarities} />
                    <PriceAndRatingChart priceAndRating={props.price_and_rating} />
                    <FlavorsChart flavors={props.flavors} />
                    <ProofChart proof={props.proof} />
                </div>
            </div>
        </AppLayout>
    );
}
