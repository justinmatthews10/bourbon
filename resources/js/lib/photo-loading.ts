import { useState } from 'react';

/** Every answer from the server has new links to the same files. */
const fileOf = (url: string | null) => url?.split('?')[0];

/** How a photo with a link that runs out is doing. One that was shown stays in sight while its new link loads. */
export function usePhotoLoading(url: string | null) {
    const [loadedFile, setLoadedFile] = useState<string>();
    const [brokenUrl, setBrokenUrl] = useState<string | null>(null);

    return {
        loaded: loadedFile !== undefined && loadedFile === fileOf(url),
        broken: url !== null && url === brokenUrl,
        onLoad: () => setLoadedFile(fileOf(url)),
        onError: () => setBrokenUrl(url),
    };
}
