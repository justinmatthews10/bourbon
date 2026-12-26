import { Field } from '@/components/field';
import { PasswordInput } from '@/components/password-input';

/** For choosing a password, at sign-up and when resetting it. */
export function NewPasswordField({ label, error }: { label: string; error?: string }) {
    return (
        <Field name="password" label={label} hint="At least 12 characters. A few random words work well." error={error}>
            {(control) => <PasswordInput {...control} autoComplete="new-password" minLength={12} required />}
        </Field>
    );
}
