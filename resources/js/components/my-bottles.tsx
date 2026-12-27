import { BottleRow } from '@/components/bottle-row';
import { PageLinks } from '@/components/page-links';
import type { OnShelf } from '@/types/shelf';

interface MyBottlesProps {
    mine: OnShelf;
    address: (page: number) => string;
}

/** The bottles of this bourbon the person has or had, finished ones last. */
export function MyBottles({ mine, address }: MyBottlesProps) {
    const { bottles, page, last_page: last } = mine;
    if (bottles.length === 0) return null;

    return (
        <section aria-labelledby="my-bottles" className="min-w-0 rounded-lg border-2 bg-panel p-4">
            <h2 id="my-bottles" className="text-lg font-medium">
                Your bottles
            </h2>
            <ul className="mt-3">
                {bottles.map((bottle) => (
                    <BottleRow key={bottle.id} bottle={bottle} />
                ))}
            </ul>
            <PageLinks label="Pages of bottles" page={page} last={last} address={address} preserveScroll />
        </section>
    );
}
