import { usePhotoLoading } from '@/lib/photo-loading';
import { cn } from '@/lib/utils';
import type { Photo } from '@/types/shelf';

const sizes = {
    medium: { loading: 'h-44 w-33', most: 'max-h-44' },
    large: { loading: 'h-80 w-60', most: 'max-h-80' },
};

interface BottlePhotoProps {
    photo: Photo;
    size: keyof typeof sizes;
}

/** The person's own photo of their bottle. Until it's there, a tile the size of an upright photo keeps its place. */
export function BottlePhoto({ photo, size }: BottlePhotoProps) {
    const { loaded, broken, onLoad, onError } = usePhotoLoading(photo.url);
    const { loading, most } = sizes[size];

    // Its address runs out after a while, for example on a page that Back brings up again.
    if (broken) {
        return <p className="my-3 text-sm text-muted-foreground">Your photo didn't load. Reload the page to see it.</p>;
    }

    return (
        <img
            src={photo.url}
            alt="Your photo of this bottle"
            data-testid="my-photo"
            onLoad={onLoad}
            onError={onError}
            className={cn('my-3 max-w-full rounded-md', loaded ? most : cn(loading, 'bg-slot'))}
        />
    );
}
