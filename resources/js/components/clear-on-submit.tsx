import * as React from 'react';

/** An old message may not be the reason if the next submit fails, so it goes as soon as one starts. */
export function ClearOnSubmit({ processing, clearErrors }: { processing: boolean; clearErrors: () => void }) {
    const clear = React.useEffectEvent(clearErrors);

    React.useEffect(() => {
        if (processing) clear();
    }, [processing]);

    return null;
}
