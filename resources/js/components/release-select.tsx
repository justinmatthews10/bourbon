import { Field } from '@/components/field';
import { Select } from '@/components/ui/select';
import { releaseKinds } from '@/lib/bourbon';
import type { Release } from '@/types';

/** Which release of the bourbon this was. Nothing to choose when it has none. */
export function ReleaseSelect({
    releases,
    chosen,
    error,
}: {
    releases: Release[];
    chosen?: number | null;
    error?: string;
}) {
    if (releases.length === 0) return null;

    return (
        <Field name="release_id" label="Release (optional)" error={error}>
            {(control) => (
                <Select {...control} defaultValue={chosen ?? ''}>
                    <option value="">Not sure, or none of these</option>
                    {releases.map(({ id, kind, label }) => (
                        <option key={id} value={id}>
                            {label} ({releaseKinds[kind].toLowerCase()})
                        </option>
                    ))}
                </Select>
            )}
        </Field>
    );
}
