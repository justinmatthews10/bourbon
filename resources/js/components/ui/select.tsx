import * as React from 'react';
import { cn } from '@/lib/utils';

/** The browser's own list: phones show it as their usual picker. Its ring is an outline: Safari draws no shadow on it. */
function Select({ className, ...props }: React.ComponentProps<'select'>) {
    return (
        <select
            data-slot="select"
            className={cn(
                'block h-11 w-full min-w-0 rounded-md border border-input bg-background px-3 text-base outline-none focus-visible:border-ring focus-visible:outline-solid focus-visible:outline-[3px] focus-visible:outline-ring aria-invalid:border-destructive',
                className,
            )}
            {...props}
        />
    );
}

export { Select };
