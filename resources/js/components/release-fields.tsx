import { useRef, useState } from 'react';

import { AvailabilityField } from '@/components/bourbon-fields';
import { Field } from '@/components/field';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Select } from '@/components/ui/select';
import { releaseKinds } from '@/lib/bourbon';
import type { EntryRelease } from '@/types/admin';

interface ReleaseFieldsProps {
    releases: EntryRelease[];
    errors: Record<string, string>;
    clearErrors: (...fields: string[]) => void;
}

interface Row {
    key: string;
    release?: EntryRelease;
}

/** Batches, years and barrel picks: any number of them, each with its own fields. */
export function ReleaseFields({ releases, errors, clearErrors }: ReleaseFieldsProps) {
    const [rows, setRows] = useState<Row[]>(() => releases.map((release) => ({ key: `${release.id}`, release })));
    const added = useRef(0);
    const addButton = useRef<HTMLButtonElement>(null);

    function add() {
        added.current += 1;
        setRows([...rows, { key: `new-${added.current}` }]);
    }

    function remove(key: string) {
        setRows(rows.filter((row) => row.key !== key));
        // Messages go by position, and the rows below move up. Clearing no names would clear every message.
        const stale = Object.keys(errors).filter((field) => field.startsWith('releases.'));
        if (stale.length > 0) clearErrors(...stale);
        addButton.current?.focus();
    }

    return (
        <section aria-labelledby="releases-heading" className="grid min-w-0 gap-4">
            <div>
                <h3 id="releases-heading" className="text-sm font-medium">
                    Releases
                </h3>
                <p className="mt-1 text-sm text-muted-foreground">
                    Batches, years and barrel picks. Leave the proof empty if it's the same as the bourbon's.
                </p>
            </div>
            {rows.map(({ key, release }, index) => {
                const name = (field: string) => `releases[${index}][${field}]`;
                const error = (field: string) => errors[`releases.${index}.${field}`];

                return (
                    <fieldset key={key} data-testid="release" className="grid min-w-0 gap-4 rounded-md border p-4">
                        <legend className="px-1 text-sm font-medium">Release {index + 1}</legend>
                        {release && <input type="hidden" name={name('id')} value={release.id} />}
                        <Field name={name('kind')} label="Kind" error={error('kind')}>
                            {(control) => (
                                <Select {...control} defaultValue={release?.kind}>
                                    {Object.entries(releaseKinds).map(([kind, label]) => (
                                        <option key={kind} value={kind}>
                                            {label}
                                        </option>
                                    ))}
                                </Select>
                            )}
                        </Field>
                        <Field name={name('label')} label="What the label says" error={error('label')}>
                            {(control) => <Input {...control} defaultValue={release?.label} required />}
                        </Field>
                        <Field name={name('proof')} label="Its own proof" error={error('proof')}>
                            {(control) => (
                                <Input {...control} inputMode="decimal" defaultValue={release?.proof ?? ''} />
                            )}
                        </Field>
                        <AvailabilityField
                            name={name('availability')}
                            value={release?.availability}
                            empty="Same as the bourbon"
                            error={error('availability')}
                        />
                        {release?.in_use ? (
                            <p data-testid="release-in-use" className="text-sm text-muted-foreground">
                                This release is on someone's shelf, so it can't be removed.
                            </p>
                        ) : (
                            <Button
                                type="button"
                                variant="outline"
                                size="touch"
                                className="justify-self-start"
                                aria-label={`Remove release ${index + 1}`}
                                onClick={() => remove(key)}
                            >
                                Remove
                            </Button>
                        )}
                    </fieldset>
                );
            })}
            {/* Stays mounted so screen readers notice the message arriving. */}
            <p
                data-testid="releases-error"
                aria-live="polite"
                className="text-sm wrap-anywhere text-destructive empty:sr-only"
            >
                {errors.releases}
            </p>
            <Button
                ref={addButton}
                type="button"
                variant="outline"
                size="touch"
                className="justify-self-start"
                data-testid="add-release"
                onClick={add}
            >
                Add a release
            </Button>
        </section>
    );
}
