import { Field } from '@/components/field';
import { TodayField } from '@/components/today-field';
import { Input } from '@/components/ui/input';
import { Select } from '@/components/ui/select';
import { releaseKinds } from '@/lib/bourbon';
import type { Release } from '@/types';

const sizes = [375, 700, 750, 1000, 1750];

interface BottleFieldsProps {
    releases: Release[];
    errors: Record<string, string>;
    values?: {
        release_id: number | null;
        price: string | null;
        store: string | null;
        purchase_date: string | null;
        size_ml: number;
    };
}

/** What's true of a bottle whatever its status. All of it is optional. */
export function BottleFields({ releases, errors, values }: BottleFieldsProps) {
    return (
        <>
            {releases.length > 0 && (
                <Field
                    name="release_id"
                    label="Release"
                    hint="Leave it if you don't know which one you have."
                    error={errors.release_id}
                >
                    {(control) => (
                        <Select {...control} defaultValue={values?.release_id ?? ''}>
                            <option value="">Not chosen</option>
                            {releases.map(({ id, kind, label }) => (
                                <option key={id} value={id}>
                                    {label} ({releaseKinds[kind].toLowerCase()})
                                </option>
                            ))}
                        </Select>
                    )}
                </Field>
            )}
            <Field
                name="price"
                label="Price you paid, in dollars"
                hint="For one bottle. Enter 0 for a gift."
                error={errors.price}
            >
                {(control) => (
                    <Input {...control} inputMode="decimal" autoComplete="off" defaultValue={values?.price ?? ''} />
                )}
            </Field>
            <Field name="store" label="Store" error={errors.store}>
                {(control) => <Input {...control} autoComplete="off" defaultValue={values?.store ?? ''} />}
            </Field>
            <TodayField
                name="purchase_date"
                label="Day you bought it"
                error={errors.purchase_date}
                defaultValue={values?.purchase_date ?? ''}
            />
            <Field name="size_ml" label="Bottle size" error={errors.size_ml}>
                {(control) => (
                    <Select {...control} defaultValue={values?.size_ml ?? 750}>
                        {sizes.map((size) => (
                            <option key={size} value={size}>
                                {size} ml
                            </option>
                        ))}
                    </Select>
                )}
            </Field>
        </>
    );
}
