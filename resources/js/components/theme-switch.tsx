import { useTheme } from '@/lib/theme';

const themes = [
    ['system', 'Same as device'],
    ['light', 'Light'],
    ['dark', 'Dark'],
] as const;

/** Changes at once, so there's nothing to save (story 0.5). */
export function ThemeSwitch() {
    const [theme, choose] = useTheme();

    return (
        <section aria-labelledby="theme" className="mt-10" data-testid="theme">
            <h2 id="theme" className="text-lg font-medium">
                Light or dark
            </h2>
            <p id="theme-hint" className="mt-1 mb-3 text-sm text-muted-foreground">
                Only for this device.
            </p>
            <div role="group" aria-labelledby="theme" aria-describedby="theme-hint" className="flex">
                {themes.map(([value, label]) => (
                    <button
                        key={value}
                        type="button"
                        aria-pressed={theme === value}
                        onClick={() => choose(value)}
                        className="min-h-11 flex-auto border border-l-0 bg-background px-3 text-sm outline-none first:rounded-l-md first:border-l last:rounded-r-md focus-visible:z-10 focus-visible:ring-[3px] focus-visible:ring-ring aria-pressed:bg-primary aria-pressed:font-medium aria-pressed:text-primary-foreground"
                    >
                        {label}
                    </button>
                ))}
            </div>
        </section>
    );
}
