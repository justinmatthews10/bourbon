import { Form, Link, usePage } from '@inertiajs/react';
import { useEffect, useRef } from 'react';

import { NameFields, StrengthFields } from '@/components/bourbon-fields';
import { ClearOnSubmit } from '@/components/clear-on-submit';
import { FocusFirstError } from '@/components/focus-first-error';
import { Button } from '@/components/ui/button';
import { AppLayout } from '@/layouts/app-layout';
import { describeAge } from '@/lib/bourbon';
import type { Product } from '@/types';

type Match = Pick<Product, 'id' | 'name' | 'brand' | 'proof' | 'age_years'>;

/** Takes focus when it appears, so screen readers read it out and it scrolls into view. */
function Matches({ matches }: { matches: Match[] }) {
    const box = useRef<HTMLDivElement>(null);

    useEffect(() => box.current?.focus(), [matches]);

    return (
        <div
            ref={box}
            role="group"
            aria-labelledby="matches-title"
            tabIndex={-1}
            data-testid="matches"
            className="rounded-lg border-2 bg-panel p-4 outline-none"
        >
            <h2 id="matches-title" className="font-medium">
                {matches.length === 1 ? 'Is it this one?' : 'Is it one of these?'}
            </h2>
            <p className="mt-1 text-sm">If it is, there's nothing to send.</p>
            <ul className="mt-2">
                {matches.map((match) => (
                    <li key={match.id} className="border-t py-2 first:border-t-0">
                        {/* A new tab, so what was typed here stays. */}
                        <a
                            href={`/catalog/${match.id}`}
                            target="_blank"
                            rel="noopener"
                            className="flex min-h-11 items-center underline"
                        >
                            <span className="min-w-0 wrap-anywhere">
                                {match.name}
                                <span className="sr-only"> (opens in a new tab)</span>
                            </span>
                        </a>
                        <span className="block text-sm wrap-anywhere text-muted-foreground">
                            {match.brand} · {match.proof} proof · {describeAge(match.age_years)}
                        </span>
                        {/* The server asks again if another match turns up that isn't listed here. */}
                        <input type="hidden" name="different_from[]" value={match.id} />
                    </li>
                ))}
            </ul>
        </div>
    );
}

export default function SuggestionsCreate({ name }: { name: string }) {
    const matches = usePage().flash.matches as Match[] | undefined;

    return (
        <AppLayout title="Add a missing whiskey" tabBarAtEnd>
            <div className="mx-auto max-w-[480px]">
                <Link href="/catalog" className="inline-flex min-h-11 items-center text-primary underline">
                    Back to the catalog
                </Link>
                <h1 className="text-2xl font-medium">Add a missing whiskey</h1>
                <p className="mt-2 mb-6 text-muted-foreground">
                    Copy what the label says. We check each one before everyone can see it.
                </p>
                {/* noValidate: the server writes the messages, shown next to each field. */}
                <Form
                    action="/suggestions"
                    method="post"
                    noValidate
                    options={{ preserveScroll: true }}
                    className="grid gap-5"
                    data-testid="suggestion-form"
                >
                    {({ errors, processing, clearErrors }) => (
                        <>
                            <ClearOnSubmit processing={processing} clearErrors={clearErrors} />
                            <FocusFirstError errors={errors} />
                            <NameFields values={{ name }} errors={errors} />
                            <StrengthFields errors={errors} />
                            {matches && <Matches matches={matches} />}
                            <Button type="submit" size="touch" disabled={processing} data-testid="suggestion-submit">
                                {processing && 'Sending…'}
                                {!processing && (matches ? 'Mine is a different one, send it' : 'Send for review')}
                            </Button>
                        </>
                    )}
                </Form>
            </div>
        </AppLayout>
    );
}
