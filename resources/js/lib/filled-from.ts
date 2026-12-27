import { usePage } from '@inertiajs/react';
import { useState } from 'react';

/**
 * The version a form's fields were filled from, to send with them. The page's own can get newer while the fields stay as
 * they are, such as after a typing mistake or a new photo. That one counts only once the server has said, about the whole
 * form, that something changed: saving again then replaces it on purpose.
 */
export function useFilledFrom(version: string) {
    const { errors, made_at: madeAt } = usePage().props;
    const [filledFrom, setFilledFrom] = useState(version);
    // Not the errors themselves: Inertia keeps the old ones when the next answer says the same.
    const [answer, setAnswer] = useState(madeAt);

    if (madeAt !== answer) {
        setAnswer(madeAt);
        if (errors.form) setFilledFrom(version);
    }

    return filledFrom;
}
