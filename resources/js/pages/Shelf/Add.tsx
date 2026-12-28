import { Form, Link } from '@inertiajs/react';
import { useEffect, useRef, useState } from 'react';

import { AskBeforeLeaving } from '@/components/ask-before-leaving';
import { BottleFields } from '@/components/bottle-fields';
import { ClearOnSubmit } from '@/components/clear-on-submit';
import { Field } from '@/components/field';
import { FocusFirstError } from '@/components/focus-first-error';
import { StopperPicker } from '@/components/stopper-picker';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { WholeFormError } from '@/components/whole-form-error';
import { AppLayout } from '@/layouts/app-layout';
import { stateNames } from '@/lib/shelf';
import type { StopperLetter } from '@/lib/stoppers';
import type { Release } from '@/types';
import type { ShelfState } from '@/types/shelf';

interface AddProps {
    product: { id: number; name: string };
    releases: Release[];
    /** Letters the person has already. `null` when this whiskey's stopper has none. */
    stoppers: StopperLetter[] | null;
    /** `null` means it isn't on the shelf yet. */
    shown: ShelfState | null;
    shown_newest: number;
    start: ShelfState | null;
}

const choices: { state: ShelfState; meaning: string }[] = [
    { state: 'owned', meaning: 'You have a bottle.' },
    { state: 'tasted', meaning: "You've had it, but have no bottle." },
    { state: 'wishlist', meaning: "You're looking for it." },
];

interface StateChoicesProps {
    chosen: ShelfState | null;
    shown: ShelfState | null;
    error?: string;
    onChoose: (state: ShelfState) => void;
}

function StateChoices({ chosen, shown, error, onChoose }: StateChoicesProps) {
    return (
        <fieldset className="grid gap-2">
            <legend className="mb-2 text-sm font-medium">Where does it go?</legend>
            {choices.map(({ state, meaning }) => (
                <label
                    key={state}
                    className="flex min-h-14 items-center gap-3 rounded-md border bg-panel px-3 py-2 has-checked:border-2 has-checked:border-primary has-focus-visible:ring-[3px] has-focus-visible:ring-ring"
                >
                    <input
                        type="radio"
                        name="state"
                        value={state}
                        checked={chosen === state}
                        onChange={() => onChoose(state)}
                        aria-invalid={!!error}
                        aria-describedby={error ? 'state-error' : undefined}
                        className="size-5 shrink-0 accent-primary outline-none"
                    />
                    <span>
                        <span className="font-medium">{stateNames[state]}</span>
                        <span className="block text-sm text-muted-foreground">
                            {meaning}
                            {shown === state && " It's here now."}
                        </span>
                    </span>
                </label>
            ))}
            <p id="state-error" aria-live="polite" className="text-sm text-destructive empty:sr-only">
                {error}
            </p>
        </fieldset>
    );
}

interface DetailsProps {
    releases: Release[];
    errors: Record<string, string>;
    onCount: (count: number) => void;
}

/** Closed at first, so saving stays one tap away. */
function Details({ releases, errors, onCount }: DetailsProps) {
    const [open, setOpen] = useState(false);
    const fields = useRef<HTMLDivElement>(null);

    useEffect(() => {
        if (open) fields.current?.querySelector<HTMLElement>('input, select')?.focus();
    }, [open]);

    if (!open) {
        return (
            <Button
                type="button"
                variant="outline"
                size="touch"
                className="h-auto min-h-11 py-2 whitespace-normal"
                onClick={() => setOpen(true)}
            >
                Add {releases.length > 0 && 'release, '}price, store, size or how many
            </Button>
        );
    }

    return (
        <div ref={fields} className="grid gap-5">
            <Field name="count" label="How many?" hint="Up to 24 that share everything below." error={errors.count}>
                {(control) => (
                    <Input
                        {...control}
                        inputMode="numeric"
                        autoComplete="off"
                        defaultValue="1"
                        onChange={(event) => onCount(Number(event.target.value))}
                    />
                )}
            </Field>
            <BottleFields releases={releases} errors={errors} />
        </div>
    );
}

export default function ShelfAdd({ product, releases, stoppers, shown, shown_newest: newest, start }: AddProps) {
    // A sealed or open bottle keeps it Owned, so then there's nothing to choose.
    const owned = shown === 'owned';
    const [chosen, setChosen] = useState<ShelfState | null>(owned ? 'owned' : start);
    const [several, setSeveral] = useState(false);

    function choose(state: ShelfState) {
        setChosen(state);
        // The bottle's fields start over, "How many?" included.
        setSeveral(false);
    }

    return (
        <AppLayout title={`Add ${product.name}`} tabBarAtEnd>
            <div className="mx-auto max-w-[480px]">
                <Link
                    href={`/catalog/${product.id}`}
                    className="inline-flex min-h-11 max-w-full items-center text-primary underline"
                >
                    <span className="min-w-0 wrap-anywhere">Back to {product.name}</span>
                </Link>
                <h1 className="mb-4 text-2xl font-medium wrap-anywhere">
                    {owned ? 'Add another bottle' : `Add ${product.name}`}
                </h1>
                {/* noValidate: the server writes the messages, shown next to each field. */}
                <Form
                    action={`/catalog/${product.id}/shelf`}
                    method="post"
                    noValidate
                    options={{ preserveScroll: true }}
                    className="grid gap-5"
                    data-testid="add-form"
                >
                    {({ errors, processing, clearErrors }) => (
                        <>
                            <AskBeforeLeaving />
                            <ClearOnSubmit processing={processing} clearErrors={clearErrors} />
                            <FocusFirstError errors={errors} />
                            <WholeFormError errors={errors} />
                            <input type="hidden" name="shown" value={shown ?? ''} />
                            <input type="hidden" name="shown_newest" value={newest} />
                            {owned ? (
                                <input type="hidden" name="state" value="owned" />
                            ) : (
                                <StateChoices chosen={chosen} shown={shown} error={errors.state} onChoose={choose} />
                            )}
                            {chosen === 'owned' && stoppers && (
                                <div>
                                    <StopperPicker has={stoppers} error={errors.stopper_letter} hidden={several} />
                                    <p role="status" className="text-sm">
                                        {several &&
                                            'Each bottle has its own letter. After you save, add it with "Change or remove" next to each one.'}
                                    </p>
                                </div>
                            )}
                            {chosen === 'owned' && (
                                <Details
                                    releases={releases}
                                    errors={errors}
                                    onCount={(count) => setSeveral(count > 1)}
                                />
                            )}
                            <Button type="submit" size="touch" disabled={processing} data-testid="add-submit">
                                {processing ? 'Saving…' : 'Save'}
                            </Button>
                        </>
                    )}
                </Form>
            </div>
        </AppLayout>
    );
}
