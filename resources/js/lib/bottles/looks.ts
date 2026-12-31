import type { Product } from '@/types';

import { americanAToG } from './american-a-g';
import { americanHToO } from './american-h-o';
import { americanOToZ } from './american-o-z';
import type { BottleLook, Looks } from './look';
import { scotch } from './scotch';
import { world } from './world';

const looks = new Map(
    Object.entries<Looks[string]>({ ...americanAToG, ...americanHToO, ...americanOToZ, ...scotch, ...world }),
);

/** Null for a brand we haven't drawn, such as one someone just added. */
export function lookFor({ name, brand }: Pick<Product, 'name' | 'brand'>): BottleLook | null {
    const found = looks.get(brand);
    if (!found) return null;
    const [usual, others] = found;

    return { ...usual, ...others?.[name] };
}
