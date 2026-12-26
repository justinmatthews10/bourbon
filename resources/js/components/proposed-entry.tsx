export type Json = string | number | boolean | null | Json[] | { [key: string]: Json };

const fieldName = (field: string) => field.replaceAll('_', ' ');

function inWords(value: Json): string {
    if (value === null || value === '') return 'nothing';
    if (Array.isArray(value)) return value.map(inWords).join('; ') || 'nothing';
    if (typeof value === 'object') {
        return Object.entries(value)
            .map(([field, part]) => `${fieldName(field)} ${inWords(part)}`)
            .join(', ');
    }

    return String(value).replaceAll('_', ' ');
}

/** What was sent in, before any edits. A person and a draft file fill in different fields, so it shows what's there. */
export function ProposedEntry({ proposed }: { proposed: Record<string, Json> }) {
    // The page lists the sources itself, as links.
    const fields = Object.entries(proposed).filter(([field]) => field !== 'sources');

    if (fields.length === 0) return <p>Nothing was recorded.</p>;

    return (
        <dl data-testid="proposed" className="grid gap-2 pb-2">
            {fields.map(([field, value]) => (
                <div key={field}>
                    <dt className="text-sm text-muted-foreground first-letter:uppercase">{fieldName(field)}</dt>
                    <dd className="wrap-anywhere">{inWords(value)}</dd>
                </div>
            ))}
        </dl>
    );
}
