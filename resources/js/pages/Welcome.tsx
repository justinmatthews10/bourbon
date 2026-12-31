import { Head, Link } from '@inertiajs/react';

import { LegalLinks } from '@/components/legal-links';
import { Button } from '@/components/ui/button';
import { useAppName } from '@/lib/app-name';

export default function Welcome() {
    const name = useAppName();

    return (
        <>
            <Head title={name} />
            <main className="flex min-h-svh items-center justify-center p-6">
                <section
                    data-testid="welcome"
                    className="w-full max-w-md rounded-lg border-2 border-trim bg-panel p-8 text-center shadow-sm"
                >
                    <h1 className="font-display text-3xl font-medium tracking-wide">{name}</h1>
                    <p className="mt-3 text-muted-foreground">Your stash, in your pocket.</p>
                    <p className="mt-3">
                        Keep track of the whiskey bottles you own, the ones you've tasted and the ones you want. Rate
                        each one and note how it tasted. Free, for people 21 and older.
                    </p>
                    <div className="mt-6 flex flex-wrap justify-center gap-3">
                        <Button asChild size="touch" className="px-6">
                            <Link href="/register" data-testid="welcome-register">
                                Sign up
                            </Link>
                        </Button>
                        <Button asChild variant="outline" size="touch" className="px-6">
                            <Link href="/login" data-testid="welcome-login">
                                Log in
                            </Link>
                        </Button>
                    </div>
                    <LegalLinks className="mt-4" />
                </section>
            </main>
        </>
    );
}
