import { Field } from '@/components/field';
import { Input } from '@/components/ui/input';

export function DateOfBirthField({ error }: { error?: string }) {
    return (
        <Field
            name="date_of_birth"
            label="Date of birth"
            hint="We ask because Bourbon is for people 21 and older."
            error={error}
        >
            {(control) => <Input {...control} type="date" max="9999-12-31" autoComplete="bday" required />}
        </Field>
    );
}
