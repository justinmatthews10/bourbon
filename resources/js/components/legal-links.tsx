import { Link } from '@inertiajs/react';

import { cn } from '@/lib/utils';

const link = 'inline-flex min-h-11 items-center text-primary underline';

export function LegalLinks({ className }: { className?: string }) {
    return (
        <nav aria-label="About this app" className={cn('flex flex-wrap justify-center gap-x-6 text-sm', className)}>
            <Link href="/privacy" className={link}>
                Privacy
            </Link>
            <Link href="/terms" className={link}>
                Terms
            </Link>
        </nav>
    );
}

/** For the sign-up forms. A new tab, because leaving the form would lose what's typed in it. */
export function AgreeToTerms() {
    return (
        <div className="mt-4 text-center text-sm">
            <p id="agree-to-terms">
                By signing up, you agree to the terms. The privacy page says what we keep about you. Both open in a new
                tab.
            </p>
            <nav aria-label="About this app" className="flex flex-wrap justify-center gap-x-6">
                <a href="/privacy" target="_blank" aria-describedby="agree-to-terms" className={link}>
                    Privacy
                </a>
                <a href="/terms" target="_blank" aria-describedby="agree-to-terms" className={link}>
                    Terms
                </a>
            </nav>
        </div>
    );
}
