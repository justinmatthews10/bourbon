import { router } from '@inertiajs/react';
import { useEffect, useRef, useState } from 'react';

import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';

const TYPING_PAUSE_MS = 250;

const isTyping = (target: EventTarget | null) =>
    target instanceof HTMLElement && (target.isContentEditable || !!target.closest('input, select, textarea, dialog'));

interface SearchBoxProps {
    label: string;
    q: string;
    address: (q: string) => string;
}

/** Searches while the person types. On a page with a keyboard, "/" jumps to it. */
export function SearchBox({ label, q, address }: SearchBoxProps) {
    const [typed, setTyped] = useState(q);
    const pause = useRef<number>(undefined);
    const box = useRef<HTMLInputElement>(null);

    useEffect(() => {
        const stop = () => window.clearTimeout(pause.current);
        // Tapping a result right after typing opens it: a search still waiting must not take over.
        const stopListening = router.on('start', stop);

        return () => {
            stop();
            stopListening();
        };
    }, []);

    useEffect(() => {
        const jump = (event: KeyboardEvent) => {
            if (event.key !== '/' || event.ctrlKey || event.metaKey || event.altKey || isTyping(event.target)) return;
            event.preventDefault();
            box.current?.focus();
        };
        document.addEventListener('keydown', jump);

        return () => document.removeEventListener('keydown', jump);
    }, []);

    // Replaces the address, so Back leaves the search instead of undoing it letter by letter.
    const search = (text: string) =>
        router.get(address(text.trim()), {}, { replace: true, preserveState: true, preserveScroll: true });

    return (
        <form
            role="search"
            onSubmit={(event) => {
                event.preventDefault();
                search(typed);
            }}
            className="grid gap-1.5"
        >
            <Label htmlFor="q">{label}</Label>
            <Input
                ref={box}
                id="q"
                name="q"
                type="search"
                value={typed}
                maxLength={100}
                autoComplete="off"
                autoCorrect="off"
                spellCheck={false}
                enterKeyHint="search"
                onChange={(event) => {
                    const text = event.target.value;
                    setTyped(text);
                    window.clearTimeout(pause.current);
                    pause.current = window.setTimeout(() => search(text), TYPING_PAUSE_MS);
                }}
            />
        </form>
    );
}
