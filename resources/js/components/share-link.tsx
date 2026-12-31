import { useState } from 'react';

import { Button } from '@/components/ui/button';

/** Shares the person's own link (story 8.2). */
export function ShareLink({ url }: { url: string }) {
    const [outcome, setOutcome] = useState<'copied' | 'failed' | null>(null);

    async function share() {
        setOutcome(null);
        // The phone's own share menu. Most computers have none, so there the link is copied.
        if ('share' in navigator) {
            try {
                await navigator.share({ url });
                return;
            } catch (error) {
                // They closed the menu.
                if (error instanceof DOMException && error.name === 'AbortError') return;
            }
        }
        try {
            await navigator.clipboard.writeText(url);
            setOutcome('copied');
        } catch {
            setOutcome('failed');
        }
    }

    return (
        <div>
            <Button type="button" size="touch" className="w-full" data-testid="share" onClick={() => void share()}>
                Share your link
            </Button>
            {/* Always there, so a screen reader notices when it says something. */}
            <div role="status" data-testid="share-outcome" className="mt-2 text-sm empty:sr-only">
                {outcome === 'copied' && 'Link copied.'}
                {outcome === 'failed' && (
                    <>
                        Couldn't copy the link. Select it and copy it yourself:
                        <span data-testid="share-link" className="mt-1 block wrap-anywhere select-all">
                            {url}
                        </span>
                    </>
                )}
            </div>
        </div>
    );
}
