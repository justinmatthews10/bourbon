import { BottleImage } from '@/components/bottle-image';
import { usePhotoLoading } from '@/lib/photo-loading';
import type { StashBourbon } from '@/lib/stash';
import { cn } from '@/lib/utils';
import type { Product } from '@/types';

interface StashPictureProps {
    bourbon: Product & Pick<StashBourbon, 'my_photo_url'>;
    /** Give it a size. */
    className: string;
    /** Draws it without whiskey. A photo stays as it is. */
    empty?: boolean;
}

/**
 * A bourbon in someone's own stash: their photo of a bottle, or the drawing if there's none, while it loads, and when it
 * doesn't. Its address runs out after a while.
 */
export function StashPicture({ bourbon, className, empty = false }: StashPictureProps) {
    const { my_photo_url: url } = bourbon;
    const { loaded, broken, onLoad, onError } = usePhotoLoading(url);
    if (!url || broken) return <BottleImage product={bourbon} small empty={empty} className={className} />;

    return (
        <span className={cn('relative block', className)}>
            {!loaded && <BottleImage product={bourbon} small empty={empty} className="size-full" />}
            {/* The name is beside it, so it adds nothing for a screen reader. */}
            <img
                src={url}
                alt=""
                data-testid="my-photo"
                loading="lazy"
                onLoad={onLoad}
                onError={onError}
                className={cn('absolute inset-0 size-full rounded-sm object-cover', !loaded && 'opacity-0')}
            />
        </span>
    );
}
