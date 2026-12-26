import * as React from 'react';

import { Label } from '@/components/ui/label';

interface ControlProps {
    id: string;
    name: string;
    'aria-describedby': string | undefined;
    'aria-invalid': boolean;
}

interface FieldProps {
    name: string;
    label: string;
    hint?: string;
    error?: string;
    children: (control: ControlProps) => React.ReactNode;
}

export function Field({ name, label, hint, error, children }: FieldProps) {
    const hintId = hint ? `${name}-hint` : undefined;
    const errorId = `${name}-error`;
    const describedBy = [error ? errorId : undefined, hintId].filter(Boolean).join(' ');

    return (
        <div className="grid gap-1.5">
            <Label htmlFor={name}>{label}</Label>
            {children({ id: name, name, 'aria-describedby': describedBy || undefined, 'aria-invalid': !!error })}
            {hint && (
                <p id={hintId} className="text-sm text-muted-foreground">
                    {hint}
                </p>
            )}
            {/* Stays mounted so screen readers notice the message arriving. */}
            <p id={errorId} data-testid={errorId} aria-live="polite" className="text-sm text-destructive empty:sr-only">
                {error}
            </p>
        </div>
    );
}
