import { Link } from '@inertiajs/react';

import { TastingForm } from '@/components/tasting-form';
import { Button } from '@/components/ui/button';
import { AppLayout } from '@/layouts/app-layout';
import { useFilledFrom } from '@/lib/filled-from';
import type { Release } from '@/types';
import type { FlavorTag, Tasting } from '@/types/tasting';

interface EditProps {
    product: { id: number; name: string };
    releases: Release[];
    tasting: Tasting;
    flavor_tags: FlavorTag[];
}

export default function TastingsEdit({ product, releases, tasting, flavor_tags: flavorTags }: EditProps) {
    const back = `/catalog/${product.id}`;
    const version = useFilledFrom(tasting.version);

    return (
        <AppLayout title="Change a tasting" tabBarAtEnd>
            <div className="mx-auto max-w-[720px]">
                <h1 className="text-2xl font-medium">Change a tasting</h1>
                <p className="mt-1 mb-6 wrap-anywhere text-muted-foreground">{product.name}</p>
                <TastingForm
                    action={`/tastings/${tasting.id}`}
                    method="put"
                    shown={{ shown_version: version }}
                    tasting={tasting}
                    releases={releases}
                    flavorTags={flavorTags}
                    submitLabel="Save changes"
                    headingLevel="h2"
                    cancel={
                        <Button asChild variant="outline" size="touch">
                            <Link href={back}>Cancel</Link>
                        </Button>
                    }
                />
            </div>
        </AppLayout>
    );
}
