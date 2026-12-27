import { Form } from '@inertiajs/react';
import * as React from 'react';
import { flushSync } from 'react-dom';

import { AskBeforeLeaving } from '@/components/ask-before-leaving';
import { ClearOnSubmit } from '@/components/clear-on-submit';
import { Field } from '@/components/field';
import { FocusFirstError } from '@/components/focus-first-error';
import { ReleaseSelect } from '@/components/release-select';
import { StarRating } from '@/components/star-rating';
import { TodayField } from '@/components/today-field';
import { Button } from '@/components/ui/button';
import { Textarea } from '@/components/ui/textarea';
import { WholeFormError } from '@/components/whole-form-error';
import type { Release } from '@/types';
import type { FlavorFamily, FlavorTag, Tasting } from '@/types/tasting';

const families: Record<FlavorFamily, string> = {
    sweet: 'Sweet',
    fruit: 'Fruit',
    spice: 'Spice',
    wood: 'Wood',
    grain: 'Grain',
    other: 'Other',
};

const notes = [
    { name: 'nose', label: 'Nose', hint: 'What you smell.' },
    { name: 'palate', label: 'Palate', hint: 'What you taste.' },
    { name: 'finish', label: 'Finish', hint: 'What stays after you swallow.' },
] as const;

type Errors = Record<string, string>;

function Flavors({ all, chosen, error }: { all: FlavorTag[]; chosen: number[]; error?: string }) {
    return (
        <div className="grid gap-4">
            {Object.entries(families).map(([family, name]) => (
                <fieldset key={family} className="min-w-0">
                    <legend className="mb-1.5 text-sm font-medium">{name}</legend>
                    <div className="flex flex-wrap gap-2">
                        {all
                            .filter((tag) => tag.family === family)
                            .map((tag) => (
                                <label
                                    key={tag.id}
                                    className="inline-flex min-h-11 cursor-pointer items-center gap-2 rounded-md border px-3 text-sm has-checked:bg-slot has-checked:font-medium has-focus-visible:ring-[3px] has-focus-visible:ring-ring"
                                >
                                    <input
                                        type="checkbox"
                                        name="flavor_tags[]"
                                        value={tag.id}
                                        defaultChecked={chosen.includes(tag.id)}
                                        className="size-6 accent-primary outline-none"
                                    />
                                    {tag.name}
                                </label>
                            ))}
                    </div>
                </fieldset>
            ))}
            {/* Stays mounted so screen readers notice the message arriving. */}
            <p data-testid="flavor_tags-error" aria-live="polite" className="text-sm text-destructive empty:sr-only">
                {error}
            </p>
        </div>
    );
}

interface NotesProps {
    tasting?: Tasting;
    flavorTags: FlavorTag[];
    errors: Errors;
    level: 'h2' | 'h3';
}

/** Closed until asked for, because stars are enough. Once open it stays, so nothing typed gets out of sight. */
function NotesAndFlavors({ tasting, flavorTags, errors, level: Heading }: NotesProps) {
    const filledIn = !!tasting && (notes.some(({ name }) => tasting[name]) || tasting.flavor_tags.length > 0);
    const [open, setOpen] = React.useState(filledIn);
    const heading = React.useRef<HTMLHeadingElement>(null);

    if (!open) {
        return (
            <Button
                type="button"
                variant="outline"
                size="touch"
                className="justify-self-start"
                data-testid="add-notes"
                onClick={() => {
                    // At once: focus that moves later takes the keyboard away from someone already typing.
                    flushSync(() => setOpen(true));
                    // The button is gone, so the keyboard goes on from here.
                    heading.current?.focus();
                }}
            >
                Add notes and flavors
            </Button>
        );
    }

    return (
        <section aria-labelledby="notes-heading" className="grid min-w-0 gap-4 border-t pt-4">
            <div>
                <Heading ref={heading} id="notes-heading" tabIndex={-1} className="font-medium outline-none">
                    Notes and flavors
                </Heading>
                <p className="mt-1 text-sm text-muted-foreground">All optional. Up to 1000 characters in each box.</p>
            </div>
            {notes.map(({ name, label, hint }) => (
                <Field key={name} name={name} label={label} hint={hint} error={errors[name]}>
                    {(control) => <Textarea {...control} rows={3} defaultValue={tasting?.[name] ?? ''} />}
                </Field>
            ))}
            <Flavors
                all={flavorTags}
                chosen={tasting?.flavor_tags.map((tag) => tag.id) ?? []}
                error={errors.flavor_tags}
            />
        </section>
    );
}

interface TastingFormProps {
    action: string;
    method: 'post' | 'put';
    /** What the page showed, so the server can tell what changed since. */
    shown: Record<string, string | number>;
    tasting?: Tasting;
    releases: Release[];
    flavorTags: FlavorTag[];
    submitLabel: string;
    /** One below the heading the form is under. */
    headingLevel?: 'h2' | 'h3';
    onSaved?: () => void;
    /** The way out without saving. */
    cancel: React.ReactNode;
}

/** For a new rating and for changing one. */
export function TastingForm({
    action,
    method,
    shown,
    tasting,
    releases,
    flavorTags,
    submitLabel,
    headingLevel = 'h3',
    onSaved,
    cancel,
}: TastingFormProps) {
    /** The messages that were there when stars were chosen. Not clearErrors: that moves focus to the next message. */
    const [answered, setAnswered] = React.useState<Errors>();

    return (
        // noValidate: the server writes the messages, shown next to each field.
        <Form
            action={action}
            method={method}
            noValidate
            options={{ preserveScroll: 'errors' }}
            onSuccess={onSaved}
            className="grid min-w-0 gap-5"
            data-testid="tasting-form"
        >
            {({ errors, processing, clearErrors }) => (
                <>
                    <AskBeforeLeaving />
                    <ClearOnSubmit processing={processing} clearErrors={clearErrors} />
                    <FocusFirstError errors={errors} />
                    <WholeFormError errors={errors} />
                    {Object.entries(shown).map(([field, value]) => (
                        <input key={field} type="hidden" name={field} value={value} />
                    ))}
                    <Field name="stars" label="Your rating" error={errors === answered ? undefined : errors.stars}>
                        {(control) => (
                            <StarRating
                                {...control}
                                defaultValue={tasting?.stars}
                                onChoose={() => setAnswered(errors)}
                            />
                        )}
                    </Field>
                    <TodayField
                        name="tasted_on"
                        label="Date tasted"
                        error={errors.tasted_on}
                        defaultValue={tasting?.tasted_on}
                    />
                    <ReleaseSelect releases={releases} chosen={tasting?.release?.id} error={errors.release_id} />
                    <NotesAndFlavors tasting={tasting} flavorTags={flavorTags} errors={errors} level={headingLevel} />
                    <div className="flex flex-wrap gap-3">
                        <Button type="submit" size="touch" disabled={processing} data-testid="tasting-submit">
                            {processing ? 'Saving…' : submitLabel}
                        </Button>
                        {cancel}
                    </div>
                </>
            )}
        </Form>
    );
}
