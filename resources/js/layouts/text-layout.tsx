import { Head, Link } from '@inertiajs/react';
import * as React from 'react';

import { LegalLinks } from '@/components/legal-links';
import { useAppName, usePageTitle } from '@/lib/app-name';

/** A page to read, the same for everyone, logged in or not. */
export function TextLayout({
    title,
    updated,
    children,
}: {
    title: string;
    updated: string;
    children: React.ReactNode;
}) {
    return (
        <>
            <Head title={usePageTitle(title)} />
            <main className="mx-auto flex max-w-2xl flex-col gap-4 p-4 sm:py-8">
                <Link href="/" className="inline-flex min-h-11 items-center self-start text-lg font-medium">
                    {useAppName()}
                </Link>
                <article className="rounded-lg border bg-panel p-5 leading-relaxed wrap-anywhere sm:p-8">
                    <h1 className="text-2xl font-medium">{title}</h1>
                    <p className="mt-1 text-sm text-muted-foreground">Last updated {updated}</p>
                    {children}
                </article>
                <LegalLinks />
            </main>
        </>
    );
}

export function Section({ title, children }: { title: string; children: React.ReactNode }) {
    return (
        <section className="mt-6 grid gap-2 [&_ul]:grid [&_ul]:list-disc [&_ul]:gap-1 [&_ul]:pl-6">
            <h2 className="text-lg font-medium">{title}</h2>
            {children}
        </section>
    );
}

/** `null` until `CONTACT_EMAIL` is set. */
export function Contact({ email }: { email: string | null }) {
    return (
        <Section title="Questions">
            {email ? (
                <p>
                    Write to{' '}
                    <a href={`mailto:${email}`} className="text-primary underline">
                        {email}
                    </a>
                    .
                </p>
            ) : (
                <p data-testid="no-contact">There's no contact address here yet.</p>
            )}
        </Section>
    );
}
