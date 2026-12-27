import { BottleImage } from '@/components/bottle-image';
import { BottlePhoto } from '@/components/bottle-photo';
import type { StashBourbon } from '@/lib/stash';
import { cn } from '@/lib/utils';

interface StashPictureProps {
    bourbon: StashBourbon;
    className?: string;
}

/** A bourbon in someone's own stash: their photo of a bottle if there's one that loads, otherwise the drawing. */
export function StashPicture({ bourbon, className }: StashPictureProps) {
    const drawing = <BottleImage product={bourbon} small className={className} />;
    if (!bourbon.my_photo_url) return drawing;

    return (
        <BottlePhoto
            photo={{ url: bourbon.my_photo_url }}
            small
            fallback={drawing}
            className={cn('rounded-sm', className)}
        />
    );
}
