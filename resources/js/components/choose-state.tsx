import { Form } from '@inertiajs/react';

import { Button } from '@/components/ui/button';
import type { ShelfState } from '@/types/shelf';

interface ChooseStateProps {
    product: { id: number; name: string };
    /** Where the page shows it now, so an old page changes nothing. */
    shown: ShelfState | null;
    state: 'tasted' | 'wishlist';
    /** In a list: come back to it, and say which bourbon the button is about. */
    stay?: boolean;
}

/** Puts a bourbon under Tasted or on the wishlist with one tap. */
export function ChooseState({ product, shown, state, stay = false }: ChooseStateProps) {
    const label = state === 'wishlist' ? 'Add to wishlist' : 'Mark as tasted';

    return (
        <Form action={`/catalog/${product.id}/shelf`} method="post" options={{ preserveScroll: stay }}>
            {({ processing }) => (
                <>
                    <input type="hidden" name="shown" value={shown ?? ''} />
                    <input type="hidden" name="state" value={state} />
                    {stay && <input type="hidden" name="stay" value="true" />}
                    <Button
                        type="submit"
                        variant="outline"
                        size="touch"
                        disabled={processing}
                        aria-label={stay ? `${label}: ${product.name}` : undefined}
                    >
                        {label}
                    </Button>
                </>
            )}
        </Form>
    );
}
