import { Field } from '@/components/field';
import { Checkbox } from '@/components/ui/checkbox';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { Select } from '@/components/ui/select';
import { Textarea } from '@/components/ui/textarea';
import { availabilityNames, styleNames } from '@/lib/bourbon';
import type { Availability, PriceRange, Style } from '@/types';

// Each part stands alone, so a shorter form can use only some of them.

export interface BourbonValues {
    name: string;
    brand: string;
    distillery_name: string;
    styles: Style[];
    proof: string;
    age_years: number | null;
    corn_percent: number | null;
    rye_percent: number | null;
    wheat_percent: number | null;
    barley_percent: number | null;
    price_range: PriceRange | null;
    availability: Availability | null;
    description: string | null;
    aliases: string[];
}

interface PartProps {
    values?: Partial<BourbonValues>;
    errors: Record<string, string>;
}

const grains = [
    ['corn_percent', 'Corn'],
    ['rye_percent', 'Rye'],
    ['wheat_percent', 'Wheat'],
    ['barley_percent', 'Barley'],
] as const;

const availabilityMeanings: Record<Availability, string> = {
    everyday: 'on most shelves, any time',
    wide: 'most good stores carry it',
    limited: 'small or seasonal releases',
    allocated: 'lottery, waitlist or one per customer',
    discontinued: 'no longer made, made once, or a yearly release almost nobody finds',
};

const availabilities = Object.keys(availabilityMeanings) as Availability[];

export function NameFields({ values, errors }: PartProps) {
    return (
        <>
            <Field name="name" label="Name" error={errors.name}>
                {(control) => <Input {...control} defaultValue={values?.name} required />}
            </Field>
            <Field name="brand" label="Brand" error={errors.brand}>
                {(control) => <Input {...control} defaultValue={values?.brand} required />}
            </Field>
            <Field
                name="distillery_name"
                label="Distillery"
                hint="Who made the whiskey. If the brand bought it from someone else, write “sourced”, then the maker if you know it, like “sourced (Name)”."
                error={errors.distillery_name}
            >
                {(control) => <Input {...control} defaultValue={values?.distillery_name} required />}
            </Field>
        </>
    );
}

export function StylesField({ values, errors }: PartProps) {
    const error = errors.styles;

    return (
        <fieldset className="grid min-w-0 gap-1.5">
            <legend className="text-sm font-medium">Styles</legend>
            <div className="grid sm:grid-cols-2">
                {Object.entries(styleNames).map(([style, label], index) => (
                    <div key={style} className="flex items-center gap-3">
                        <Checkbox
                            id={`style-${style}`}
                            name="styles[]"
                            value={style}
                            defaultChecked={values?.styles?.includes(style as Style)}
                            // On the first box, so focus lands on it and its message is read out.
                            aria-invalid={index === 0 && !!error}
                            aria-describedby={index === 0 && error ? 'styles-error' : undefined}
                        />
                        <Label htmlFor={`style-${style}`} className="flex min-h-11 flex-1 items-center">
                            {label}
                        </Label>
                    </div>
                ))}
            </div>
            <p
                id="styles-error"
                data-testid="styles-error"
                aria-live="polite"
                className="text-sm text-destructive empty:sr-only"
            >
                {error}
            </p>
        </fieldset>
    );
}

export function StrengthFields({ values, errors }: PartProps) {
    return (
        <div className="grid items-start gap-4 sm:grid-cols-2">
            <Field name="proof" label="Proof" error={errors.proof}>
                {(control) => <Input {...control} inputMode="decimal" defaultValue={values?.proof} required />}
            </Field>
            <Field
                name="age_years"
                label="Age in years"
                hint="Leave it empty if the label doesn't say."
                error={errors.age_years}
            >
                {(control) => <Input {...control} inputMode="numeric" defaultValue={values?.age_years ?? ''} />}
            </Field>
        </div>
    );
}

export function GrainFields({ values, errors }: PartProps) {
    return (
        <fieldset className="min-w-0">
            <legend className="text-sm font-medium">Grains, in percent</legend>
            <p className="mt-1 mb-3 text-sm text-muted-foreground">Leave all four empty if the producer doesn't say.</p>
            <div className="grid grid-cols-2 items-start gap-4 sm:grid-cols-4">
                {grains.map(([name, label]) => (
                    <Field key={name} name={name} label={label} error={errors[name]}>
                        {(control) => <Input {...control} inputMode="numeric" defaultValue={values?.[name] ?? ''} />}
                    </Field>
                ))}
            </div>
        </fieldset>
    );
}

export function PriceField({ values, errors }: PartProps) {
    return (
        <Field name="price_range" label="Price range" error={errors.price_range}>
            {(control) => (
                <Select {...control} defaultValue={values?.price_range ?? ''}>
                    <option value="">Not known</option>
                    <option value="$">$ (cheapest)</option>
                    <option value="$$">$$</option>
                    <option value="$$$">$$$</option>
                    <option value="$$$$">$$$$ (most expensive)</option>
                </Select>
            )}
        </Field>
    );
}

export function DescriptionField({ values, errors }: PartProps) {
    return (
        <Field
            name="description"
            label="Description"
            hint="Two or three sentences in our own words, as one paragraph."
            error={errors.description}
        >
            {(control) => <Textarea {...control} rows={4} defaultValue={values?.description ?? ''} />}
        </Field>
    );
}

export function OtherNamesField({ values, errors }: PartProps) {
    return (
        <Field
            name="aliases"
            label="Other names"
            hint="One per line. People can search for these too."
            error={errors.aliases}
        >
            {(control) => <Textarea {...control} rows={3} defaultValue={values?.aliases?.join('\n')} />}
        </Field>
    );
}

interface AvailabilityFieldProps {
    name: string;
    value?: string | null;
    /** The choice that means nothing is chosen. */
    empty: string;
    hint?: string;
    error?: string;
}

export function AvailabilityField({ name, value, empty, hint, error }: AvailabilityFieldProps) {
    return (
        <Field name={name} label="How hard it is to find" hint={hint} error={error}>
            {(control) => (
                <Select {...control} defaultValue={value ?? ''}>
                    <option value="">{empty}</option>
                    {availabilities.map((availability) => (
                        <option key={availability} value={availability}>
                            {availabilityNames[availability]}: {availabilityMeanings[availability]}
                        </option>
                    ))}
                </Select>
            )}
        </Field>
    );
}
