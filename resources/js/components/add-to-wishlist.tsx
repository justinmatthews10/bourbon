import { Form } from '@inertiajs/react';

import { Icon } from '@/components/icon';
import { Button } from '@/components/ui/button';
import { cn } from '@/lib/utils';

interface AddToWishlistProps {
    /** One that isn't on the person's shelf at all. */
    product: { id: number; name: string };
    /** In a row, where there's no room for words. */
    iconOnly?: boolean;
    className?: string;
}

/** Puts a friend's whiskey on the person's own wishlist, and stays on the friend's page where it was. */
export function AddToWishlist({ product, iconOnly = false, className }: AddToWishlistProps) {
    return (
        <Form
            action={`/catalog/${product.id}/shelf`}
            method="post"
            options={{ preserveScroll: true, preserveState: true }}
        >
            {({ processing }) => (
                <>
                    <input type="hidden" name="shown" value="" />
                    <input type="hidden" name="state" value="wishlist" />
                    <input type="hidden" name="stay" value="true" />
                    <Button
                        type="submit"
                        variant="outline"
                        size="touch"
                        // Not `disabled`: that loses the keyboard focus, and it's still needed when this fails.
                        aria-disabled={processing}
                        onClick={(event) => processing && event.preventDefault()}
                        // Starts with the words on it, for whoever says them.
                        aria-label={`Add to your wishlist: ${product.name}`}
                        data-testid="add-to-wishlist"
                        className={cn('aria-disabled:opacity-50', iconOnly && 'w-11 px-0', className)}
                    >
                        <Icon name="bookmark" className="size-5" />
                        {!iconOnly && 'Add to your wishlist'}
                    </Button>
                </>
            )}
        </Form>
    );
}
