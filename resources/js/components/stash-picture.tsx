import { BottleImage } from '@/components/bottle-image';
import type { StashBourbon } from '@/lib/stash';

/** The picture of a bourbon in someone's own stash, in the list, the grid and the details. Their own photo goes here. */
export function StashPicture({ bourbon, className }: { bourbon: StashBourbon; className?: string }) {
    return <BottleImage product={bourbon} small className={className} />;
}
