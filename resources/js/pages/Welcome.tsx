import { Head, Link } from '@inertiajs/react';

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
                    <p className="mt-3 text-muted-foreground">Your shelf, in your pocket.</p>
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
                </section>
            </main>
        </>
    );
}
