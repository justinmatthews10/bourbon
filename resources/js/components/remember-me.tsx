import { Checkbox } from '@/components/ui/checkbox';
import { Label } from '@/components/ui/label';

export function RememberMe() {
    return (
        <div className="flex items-center gap-3">
            <Checkbox id="remember" name="remember" />
            <Label htmlFor="remember" className="flex min-h-11 flex-1 items-center">
                Keep me logged in
            </Label>
        </div>
    );
}

/** A checkbox submits "on" or nothing; the server expects a boolean. */
export function withRememberFlag<T extends Record<string, unknown>>(data: T) {
    return { ...data, remember: data.remember === 'on' };
}
