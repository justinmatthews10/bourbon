import { useState, type ReactNode } from 'react';

import { cn } from '@/lib/utils';
import type { Photo } from '@/types/shelf';

interface BottlePhotoProps {
    photo: Pick<Photo, 'url'>;
    /** Beside the name in a list, where the picture adds nothing for a screen reader. */
    small?: boolean;
    /** In a list: what to show when it doesn't load. */
    fallback?: ReactNode;
    className?: string;
}

/** The person's own photo of their bottle. Give it a height, so nothing jumps while it loads. */
export function BottlePhoto({ photo, small = false, fallback = null, className }: BottlePhotoProps) {
    const [brokenUrl, setBrokenUrl] = useState<string | null>(null);

    // Its address runs out after a while, for example on a page that Back brings up again.
    if (photo.url === brokenUrl) {
        return small ? (
            fallback
        ) : (
            <p className="mt-3 text-sm text-muted-foreground">Your photo didn't load. Reload the page to see it.</p>
        );
    }

    return (
        <img
            src={photo.url}
            alt={small ? '' : 'Your photo of this bottle'}
            data-testid="my-photo"
            loading={small ? 'lazy' : undefined}
            onError={() => setBrokenUrl(photo.url)}
            className={cn(
                small ? 'h-20 w-15 shrink-0 rounded-md object-cover' : 'w-full object-contain object-left',
                className,
            )}
        />
    );
}
