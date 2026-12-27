import { useEffect, useRef, useState } from 'react';

import { Field } from '@/components/field';
import { Input } from '@/components/ui/input';
import { localToday, tooLate } from '@/lib/dates';

interface TodayFieldProps {
    name: string;
    label: string;
    hint?: string;
    error?: string;
    /** Left out, it starts at the person's own today. An empty text starts it empty. */
    defaultValue?: string;
    onChange?: (day: string) => void;
}

/** A day something happened: today or earlier. The form it's in isn't sent with a later one. */
export function TodayField({ defaultValue, onChange, error, ...field }: TodayFieldProps) {
    const input = useRef<HTMLInputElement>(null);
    const [problem, setProblem] = useState<string>();

    useEffect(() => {
        const form = input.current?.form;

        // On the form itself, so it comes before the handler that sends it.
        function check(event: SubmitEvent) {
            const found = tooLate(input.current!.value);
            setProblem(found);
            if (!found) return;
            // Only the first of several dates takes focus.
            if (!event.defaultPrevented) input.current!.focus();
            event.preventDefault();
            event.stopPropagation();
        }

        form?.addEventListener('submit', check);
        return () => form?.removeEventListener('submit', check);
    }, []);

    return (
        <Field {...field} error={problem ?? error}>
            {(control) => (
                <Input
                    {...control}
                    ref={input}
                    type="date"
                    min="1900-01-01"
                    max={localToday()}
                    defaultValue={defaultValue ?? localToday()}
                    onChange={(event) => {
                        setProblem(undefined);
                        onChange?.(event.target.value);
                    }}
                />
            )}
        </Field>
    );
}
