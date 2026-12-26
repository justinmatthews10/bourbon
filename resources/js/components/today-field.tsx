import { Field } from '@/components/field';
import { Input } from '@/components/ui/input';
import { localToday } from '@/lib/dates';

interface TodayFieldProps {
    name: string;
    label: string;
    hint?: string;
    error?: string;
    /** Left out, it starts at the person's own today. An empty text starts it empty. */
    defaultValue?: string;
    onChange?: (day: string) => void;
}

/** A day something happened: today or earlier. */
export function TodayField({ defaultValue, onChange, ...field }: TodayFieldProps) {
    return (
        <Field {...field}>
            {(control) => (
                <Input
                    {...control}
                    type="date"
                    min="1900-01-01"
                    max={localToday()}
                    defaultValue={defaultValue ?? localToday()}
                    onChange={(event) => onChange?.(event.target.value)}
                />
            )}
        </Field>
    );
}
