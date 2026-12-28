import { useState } from 'react';

import { Button } from '@/components/ui/button';

/** Shares the person's own link (story 8.2). */
export function ShareUsername({ url }: { url: string }) {
    const [outcome, setOutcome] = useState('');

    async function share() {
        setOutcome('');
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
            setOutcome('Link copied.');
        } catch {
            setOutcome("Couldn't copy the link. Select it above and copy it yourself.");
        }
    }

    return (
        <section className="rounded-lg border-2 bg-panel p-4">
            <h2 className="text-lg font-medium">Share your username</h2>
            <p className="mt-1">
                Send this link to as many people as you like. It lets them ask you. You still choose who to accept.
            </p>
            <p data-testid="share-link" className="mt-2 wrap-anywhere select-all">
                {url}
            </p>
            <div className="mt-3 flex flex-wrap items-center gap-3">
                <Button type="button" variant="outline" size="touch" data-testid="share" onClick={() => void share()}>
                    Share
                </Button>
                {/* Always there, so a screen reader notices when it says something. */}
                <p role="status" data-testid="share-outcome" className="text-sm empty:sr-only">
                    {outcome}
                </p>
            </div>
        </section>
    );
}
