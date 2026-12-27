import { usePage } from '@inertiajs/react';
import { useRef } from 'react';

import { BottlePhoto } from '@/components/bottle-photo';
import { ConfirmRemove } from '@/components/confirm-remove';
import { Button } from '@/components/ui/button';
import { usePhotoUpload } from '@/lib/use-photo-upload';
import type { BottleDetails } from '@/types/shelf';

/** Adds, replaces or removes the person's own photo of a bottle. */
export function BottlePhotoControl({ bottle: { id, photo } }: { bottle: Pick<BottleDetails, 'id' | 'photo'> }) {
    const { photos } = usePage().props;
    const picker = useRef<HTMLInputElement>(null);
    const { step, problem, choose, retry } = usePhotoUpload(id, photo?.id ?? null);
    if (!photos) return null;

    return (
        <section id="photo" aria-labelledby="photo-title" className="mt-8 border-t pt-6">
            <h2 id="photo-title" className="font-medium">
                Your photo
            </h2>
            <p className="mt-1 mb-3 text-sm text-muted-foreground">
                Only you can see it. It's saved without the place and time it was taken.
            </p>
            {photo && <BottlePhoto photo={photo} className="mb-3 h-80" />}
            <input
                ref={picker}
                type="file"
                accept="image/*"
                hidden
                data-testid="photo-file"
                onChange={({ currentTarget }) => {
                    const file = currentTarget.files?.[0];
                    // So choosing the same file again counts as a new choice.
                    currentTarget.value = '';
                    if (file) void choose(file);
                }}
            />
            <div className="flex flex-wrap gap-2">
                {retry && (
                    <Button type="button" size="touch" onClick={retry}>
                        Try again
                    </Button>
                )}
                {/* Not `disabled`, which would take keyboard focus away. */}
                <Button
                    type="button"
                    variant="outline"
                    size="touch"
                    aria-disabled={step !== null}
                    aria-describedby="photo-news"
                    className="aria-disabled:opacity-50"
                    onClick={() => step === null && picker.current?.click()}
                >
                    {photo ? 'Choose another photo' : 'Add a photo'}
                </Button>
                {photo && step === null && (
                    <ConfirmRemove
                        action={`/bottles/${id}/photo`}
                        shown={{ shown_photo: photo.id }}
                        label="Remove photo"
                        title="Remove this photo?"
                        data-testid="remove-photo"
                    >
                        It's deleted for good. The bottle stays.
                    </ConfirmRemove>
                )}
            </div>
            {/* Stays mounted so screen readers notice the message arriving. */}
            <p id="photo-news" aria-live="polite" className="mt-2 text-sm empty:sr-only">
                {step ?? (problem && <span className="text-destructive">{problem}</span>)}
            </p>
        </section>
    );
}
