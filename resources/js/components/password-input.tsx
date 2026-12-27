import * as React from 'react';

import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';

export function PasswordInput(props: Omit<React.ComponentProps<typeof Input>, 'type'>) {
    const [visible, setVisible] = React.useState(false);

    return (
        <div className="flex gap-2">
            <Input
                {...props}
                type={visible ? 'text' : 'password'}
                autoCapitalize="none"
                autoCorrect="off"
                spellCheck={false}
            />
            <Button
                type="button"
                variant="outline"
                size="touch"
                className="min-w-16"
                aria-label={visible ? 'Hide password' : 'Show password'}
                aria-controls={props.id}
                data-testid="password-toggle"
                onClick={() => setVisible(!visible)}
            >
                {visible ? 'Hide' : 'Show'}
            </Button>
        </div>
    );
}
