import { usePage } from '@inertiajs/react';

import { Button } from '@/components/ui/button';

/** A plain link, because the next page is on Google's site. Hidden when Google login isn't set up. */
export function GoogleLogin() {
    const { google_login: available } = usePage<{ google_login: boolean }>().props;

    if (!available) return null;

    return (
        <>
            <Button asChild variant="outline" size="touch" className="w-full">
                <a href="/auth/google/redirect" data-testid="google-login">
                    Continue with Google
                </a>
            </Button>
            <div className="my-4 flex items-center gap-3 text-sm text-muted-foreground">
                <span aria-hidden className="h-px flex-1 bg-border" />
                or
                <span aria-hidden className="h-px flex-1 bg-border" />
            </div>
        </>
    );
}
