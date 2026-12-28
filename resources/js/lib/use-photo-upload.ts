import { router, usePage } from '@inertiajs/react';
import { useEffect, useEffectEvent, useRef, useState } from 'react';

import { watchPhoto } from '@/lib/ask-before-leaving';
import { PhotoProblem, preparePhoto } from '@/lib/prepare-photo';

/** Why an attempt was called off, so nothing of it goes on. */
const LEFT = 'left';

/** The address works for 5 minutes, so a slower upload is lost anyway. */
const LONGEST_WAIT_MS = 4 * 60_000;

const stay = { preserveScroll: true, preserveState: true } as const;

interface Attempt {
    photo: Blob;
    /** The photo the page showed when they chose this one. */
    shown: number | null;
    /** Set once the photo is in storage. */
    upload?: number;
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
    /** For the whole attempt, from making the photo ready to saving it. */
    const current = useRef<AbortController | null>(null);
    /** The app was turned down, such as for a bottle that's gone. Then there's nothing left to wait for. */
    const refused = useRef(false);
    const address = `/bottles/${bottle}/photo`;

    const isMoving = useEffectEvent(() => step !== null && !refused.current);
    const askBeforeLeaving = useEffectEvent((url?: URL) => {
        if (!isMoving() || url?.pathname.startsWith(address)) return true;

        if (!window.confirm("Your photo isn't saved yet. Leave anyway?")) return false;
        // Now, not once the next page is there: until then this would still go on, and stop that page from loading.
        current.current?.abort(LEFT);
        stop('Stopped sending your photo.');

        return true;
    });
    useEffect(
        // Someone who just chose to stay, because of what they typed, isn't asked about the photo too.
        () => router.on('before', (event) => event.defaultPrevented || askBeforeLeaving(event.detail.visit.url)),
        [],
    );
    // Back, reloading and closing the tab.
    useEffect(() => watchPhoto({ isMoving: () => isMoving(), mayLeave: () => askBeforeLeaving() }), []);
    // Leaving the page stops it. The server deletes what already arrived.
    useEffect(() => () => current.current?.abort(LEFT), []);

    function stop(message = '') {
        setStep(null);
        setProblem(message);
    }

    function start() {
        refused.current = false;
        current.current = new AbortController();

        return current.current;
    }

    async function sendFile({ url, type }: { url: string; type: string }, photo: Blob, controller: AbortController) {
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

    function save(next: Attempt) {
        setAttempt(next);
        setProblem('');
        setStep('Saving your photo…');
        router.put(
            address,
            { upload: next.upload, shown_photo: next.shown },
            {
                ...stay,
                onHttpException: () => void (refused.current = true),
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

    function send(next: Attempt, controller: AbortController) {
        setProblem('');
        setStep('Sending your photo…');
        let sent = false;
        router.post(
            `${address}/uploads`,
            { size: next.photo.size },
            {
                ...stay,
                onHttpException: () => void (refused.current = true),
                onSuccess: ({ flash: { upload } }) => {
                    if (!upload) return;
                    sent = true;
                    void sendFile(upload, next.photo, controller).then((arrived) => {
                        if (controller.signal.reason === LEFT) return;
                        if (arrived) save({ ...next, upload: upload.id });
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
        const controller = start();
        setAttempt(null);
        setProblem('');
        setStep('Getting your photo ready…');
        try {
            const next = { photo: await preparePhoto(file, mostBytes), shown };
            if (controller.signal.aborted) return;
            setAttempt(next);
            send(next, controller);
        } catch (error) {
            if (controller.signal.aborted) return;
            stop(error instanceof PhotoProblem ? error.message : "Couldn't read that photo. Try another one.");
        }
    }

    function retry(attempt: Attempt) {
        const controller = start();
        // The same upload again: if only the answer got lost, the server says it's saved.
        if (attempt.upload) save(attempt);
        else send(attempt, controller);
    }

    return { step, problem, choose, retry: attempt && step === null ? () => retry(attempt) : null };
}
