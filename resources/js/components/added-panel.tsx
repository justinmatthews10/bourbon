import { Link } from '@inertiajs/react';
import { useState, type ReactNode, type RefObject } from 'react';

import { Button } from '@/components/ui/button';
import { addAddress, findAddress, rateAddress } from '@/lib/shelf';

interface PanelProps {
    ref: RefObject<HTMLDivElement | null>;
    message: RefObject<HTMLParagraphElement | null>;
    text: string;
    children: ReactNode;
    'data-testid': string;
}

/** That it worked, and what's next. Filled, not outlined: an outline looks like a search box. */
function Panel({ ref, message, text, children, 'data-testid': testId }: PanelProps) {
    return (
        <div
            ref={ref}
            data-testid={testId}
            className="mx-auto mb-4 max-w-[720px] scroll-my-4 rounded-lg bg-slot p-4 lg:max-w-4xl"
        >
            <div className="flex items-center gap-3">
                <svg
                    aria-hidden="true"
                    viewBox="0 0 24 24"
                    fill="none"
                    strokeWidth="2.5"
                    strokeLinecap="round"
                    strokeLinejoin="round"
                    className="size-9 shrink-0 rounded-full bg-primary stroke-primary-foreground p-1.5"
                >
                    <path d="M5 13l4.5 4.5L19 7.5" />
                </svg>
                <p
                    ref={message}
                    role="status"
                    tabIndex={-1}
                    data-testid="status"
                    className="min-w-0 text-lg font-medium wrap-anywhere outline-none"
                >
                    {text}
                </p>
            </div>
            {children}
        </div>
    );
}

interface AddedPanelProps extends Pick<PanelProps, 'ref' | 'message'> {
    /** The bourbon's id, and what was added. */
    added: { product: number; message: string };
}

/** After adding bottles. */
export function AddedPanel({ added, ...panel }: AddedPanelProps) {
    return (
        <Panel {...panel} text={added.message} data-testid="added">
            <div className="mt-4 flex flex-wrap gap-2">
                <Button asChild size="touch">
                    <Link href="/shelf">View my stash</Link>
                </Button>
                <Button asChild variant="outline" size="touch">
                    <Link href={findAddress('owned')}>Add another whiskey</Link>
                </Button>
                <Button asChild variant="outline" size="touch">
                    <Link href={rateAddress(added.product)}>Rate a pour</Link>
                </Button>
            </div>
        </Panel>
    );
}

interface SentPanelProps extends Pick<PanelProps, 'ref' | 'message' | 'text'> {
    /** The whiskey's id. */
    sent: number;
}

/** After sending a missing whiskey for review. It isn't in their stash yet, and that's easily missed. */
export function SentPanel({ sent, ...panel }: SentPanelProps) {
    const [asks, setAsks] = useState(true);

    return (
        <Panel {...panel} data-testid="sent">
            {asks && (
                <>
                    <p className="mt-3">Do you have a bottle of it? You can add it to your stash now.</p>
                    <div className="mt-3 flex flex-wrap gap-2">
                        <Button asChild size="touch">
                            <Link href={addAddress(sent, 'owned')}>Yes, add my bottle</Link>
                        </Button>
                        <Button
                            type="button"
                            variant="outline"
                            size="touch"
                            onClick={() => {
                                setAsks(false);
                                panel.message.current?.focus();
                            }}
                        >
                            Not now
                        </Button>
                    </div>
                </>
            )}
        </Panel>
    );
}
