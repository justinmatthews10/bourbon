import { router, usePage } from '@inertiajs/react';
import { useEffect, useEffectEvent, useRef, useState } from 'react';

import { PhotoProblem, preparePhoto } from '@/lib/prepare-photo';

/** The address works for 5 minutes, so a slower upload is lost anyway. */
const LONGEST_WAIT_MS = 4 * 60_000;

const stay = { preserveScroll: true, preserveState: true } as const;

interface Attempt {
    photo: Blob;
    /** The photo the page showed when they chose this one. */
    shown: number | null;
}

/**
 * Puts a photo on a bottle: makes it small, asks the server where to send it, sends it straight to storage, and has the
 * server check it. After a failure `retry` sends the same photo again: one that was just taken may not be saved anywhere.
 */
export function usePhotoUpload(bottle: number, shown: number | null) {
    const mostBytes = usePage().props.photos?.most_bytes ?? 0;
    const [step, setStep] = useState<string | null>(null);
    const [problem, setProblem] = useState('');
    const [attempt, setAttempt] = useState<Attempt | null>(null);
    const sending = useRef<AbortController | null>(null);
    const address = `/bottles/${bottle}/photo`;

    const askBeforeLeaving = useEffectEvent((url: URL) => {
        if (step === null || url.pathname.startsWith(address)) return true;

        return window.confirm("Your photo isn't saved yet. Leave anyway?");
    });
    useEffect(() => router.on('before', ({ detail: { visit } }) => askBeforeLeaving(visit.url)), []);
    // Leaving the page stops it. The server deletes what already arrived.
    useEffect(() => () => sending.current?.abort('left'), []);

    function stop(message = '') {
        setStep(null);
        setProblem(message);
    }

    async function sendFile({ url, type }: { url: string; type: string }, photo: Blob) {
        const controller = new AbortController();
        sending.current = controller;
        const timer = window.setTimeout(() => controller.abort(), LONGEST_WAIT_MS);
        try {
            // Not through Inertia: storage gets no cookie, and nothing that says whose page this is.
            const answer = await fetch(url, {
                method: 'PUT',
                headers: { 'Content-Type': type },
                body: photo,
                credentials: 'omit',
                referrerPolicy: 'no-referrer',
                signal: controller.signal,
            });

            return answer.ok;
        } catch {
            return false;
        } finally {
            window.clearTimeout(timer);
        }
    }

    function save(upload: number, shownPhoto: number | null) {
        setStep('Saving your photo…');
        router.put(
            address,
            { upload, shown_photo: shownPhoto },
            {
                ...stay,
                onSuccess: () => setAttempt(null),
                onError: (errors) => {
                    // The server looked at this one and refused it. Sending it again won't help.
                    setAttempt(null);
                    setProblem(errors.photo ?? '');
                },
                onFinish: () => setStep(null),
            },
        );
    }

    function send(next: Attempt) {
        setProblem('');
        setStep('Sending your photo…');
        let sent = false;
        router.post(
            `${address}/uploads`,
            { size: next.photo.size },
            {
                ...stay,
                onSuccess: ({ flash: { upload } }) => {
                    if (!upload) return;
                    sent = true;
                    void sendFile(upload, next.photo).then((arrived) => {
                        if (sending.current?.signal.reason === 'left') return;
                        if (arrived) save(upload.id, next.shown);
                        else stop("Couldn't send your photo. Check your connection and try again.");
                    });
                },
                onError: (errors) => setProblem(errors.photo ?? errors.size ?? ''),
                // Without an answer, RequestProblem says why.
                onFinish: () => {
                    if (!sent) setStep(null);
                },
            },
        );
    }

    async function choose(file: Blob) {
        setAttempt(null);
        setProblem('');
        setStep('Getting your photo ready…');
        try {
            const next = { photo: await preparePhoto(file, mostBytes), shown };
            setAttempt(next);
            send(next);
        } catch (error) {
            stop(error instanceof PhotoProblem ? error.message : "Couldn't read that photo. Try another one.");
        }
    }

    return { step, problem, choose, retry: attempt && step === null ? () => send(attempt) : null };
}
