/** The person's own today, as `2026-05-20`. The server's can be a day off. */
export function localToday() {
    const now = new Date();
    const twoDigits = (number: number) => String(number).padStart(2, '0');

    return `${now.getFullYear()}-${twoDigits(now.getMonth() + 1)}-${twoDigits(now.getDate())}`;
}

/**
 * What's wrong with a day something happened, if it's after the person's own today. The server can't tell: it doesn't
 * know where they are, so it lets a day through that has begun anywhere.
 */
export const tooLate = (day: string) =>
    day > localToday() ? "That date's in the future. Pick today or earlier." : undefined;

const month = new Intl.DateTimeFormat('en-US', { month: 'short', year: 'numeric', timeZone: 'UTC' });

/** `2026-05-20` as "May 2026". */
export const describeMonth = (day: string) => month.format(new Date(`${day}T00:00:00Z`));

const written = new Intl.DateTimeFormat('en-US', { dateStyle: 'medium', timeZone: 'UTC' });

/** `2026-05-20` as "May 20, 2026", the same day wherever the person is. */
export const describeDay = (day: string) => written.format(new Date(`${day}T00:00:00Z`));
