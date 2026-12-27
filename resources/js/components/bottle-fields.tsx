import { Field } from '@/components/field';
import { ReleaseSelect } from '@/components/release-select';
import { TodayField } from '@/components/today-field';
import { Input } from '@/components/ui/input';
import { Select } from '@/components/ui/select';
import type { Release } from '@/types';
import type { BottleDetails } from '@/types/shelf';

const sizes = [375, 700, 750, 1000, 1750];

interface BottleFieldsProps {
    releases: Release[];
    errors: Record<string, string>;
    values?: Pick<BottleDetails, 'price' | 'store' | 'purchase_date' | 'size_ml'> & { release_id: number | null };
}

/** What's true of a bottle whatever its status. All of it is optional. */
export function BottleFields({ releases, errors, values }: BottleFieldsProps) {
    return (
        <>
            <ReleaseSelect releases={releases} chosen={values?.release_id} error={errors.release_id} />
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
