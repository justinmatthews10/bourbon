import { router } from '@inertiajs/react';
import { useEffect, useRef, useState } from 'react';

import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { cn } from '@/lib/utils';

const TYPING_PAUSE_MS = 250;
/** Most answers are there before this, and then there's nothing to say. */
const LATE_MS = 600;

function describeLate(text: string, q: string) {
    if (!text) return `This is still the answer for "${q}".`;

    return `No answer for "${text}" yet.${q && ` This is still the one for "${q}".`}`;
}

interface SearchBoxProps {
    label: string;
    /** The search that the page shows the answer to. */
    q: string;
    address: (q: string) => string;
    onType?: (text: string) => void;
    /** Whether a search is a step of its own for Back. */
    addsStep?: boolean;
    /** Says what it's for inside the box. The label is then only read out. */
    compact?: boolean;
}

/** Searches while the person types. */
export function SearchBox({ label, q, address, onType, addsStep = false, compact = false }: SearchBoxProps) {
    const [typed, setTyped] = useState(q);
    const pause = useRef<number>(undefined);
    /** A search that's taking long, or got no answer at all. */
    const [late, setLate] = useState<string>();
    const lateTimer = useRef<number>(undefined);

    useEffect(() => {
        const stop = () => window.clearTimeout(pause.current);
        // Tapping a result right after typing opens it: a search still waiting must not take over.
        const stopListening = router.on('start', stop);
        // Any answer, because a filter chosen meanwhile asks for the search too.
        const stopWaiting = router.on('success', () => {
            window.clearTimeout(lateTimer.current);
            setLate(undefined);
        });

        return () => {
            stop();
            stopListening();
            stopWaiting();
            window.clearTimeout(lateTimer.current);
        };
    }, []);

    // Usually replaces the address, so Back leaves the search instead of undoing it letter by letter.
    const search = (text: string) => {
        window.clearTimeout(lateTimer.current);
        lateTimer.current = window.setTimeout(() => setLate(text.trim()), LATE_MS);
        router.get(
            address(text.trim()),
            {},
            {
                replace: !addsStep,
                preserveState: true,
                preserveScroll: true,
            },
        );
    };

    return (
        <form
            role="search"
            onSubmit={(event) => {
                event.preventDefault();
                search(typed);
            }}
            className="grid gap-1.5"
        >
            <Label htmlFor="q" className={cn(compact && 'sr-only')}>
                {label}
            </Label>
            <Input
                id="q"
                name="q"
                type="search"
                placeholder={compact ? label : undefined}
                value={typed}
                maxLength={100}
                autoComplete="off"
                autoCorrect="off"
                spellCheck={false}
                enterKeyHint="search"
                onChange={(event) => {
                    const text = event.target.value;
                    setTyped(text);
                    onType?.(text);
                    window.clearTimeout(pause.current);
                    pause.current = window.setTimeout(() => search(text), TYPING_PAUSE_MS);
                }}
            />
            {/* Always there, so a screen reader notices when it says something. */}
            <p role="status" data-testid="late-answer" className="text-sm wrap-anywhere empty:sr-only">
                {late !== undefined && describeLate(late, q)}
            </p>
        </form>
    );
}
