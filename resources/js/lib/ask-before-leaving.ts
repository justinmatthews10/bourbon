import { router } from '@inertiajs/react';

/** Not in TypeScript's own list yet. Browsers from before 2026 may not have it. */
interface HistoryPlaces extends EventTarget {
    currentEntry: { key: string } | null;
    traverseTo(key: string): unknown;
}
type MovedEvent = Event & { from: { key: string } };

/** A photo on its way to being saved. It asks about links itself. */
interface MovingPhoto {
    isMoving(): boolean;
    mayLeave(): boolean;
}

let form: HTMLFormElement | null = null;
let question = '';
let photo: MovingPhoto | null = null;
/** What they said may go, until that one attempt to leave ends. It can take a second step, such as a full page load. */
let givenUp: string | undefined;

const contents = (from: HTMLFormElement) => JSON.stringify([...new FormData(from)]);

/** Compared with how the page filled it in. Inertia's own `isDirty` misses stars that are tapped, and counts empty fields that were only opened. */
function isChanged(field: Element) {
    if (field instanceof HTMLSelectElement) {
        const options = [...field.options];
        return field.value !== (options.find((option) => option.defaultSelected) ?? options[0])?.value;
    }
    // A text field turns every line ending into the same one.
    if (field instanceof HTMLTextAreaElement)
        return field.value.trim() !== field.defaultValue.replace(/\r\n?/g, '\n').trim();
    if (!(field instanceof HTMLInputElement) || field.type === 'hidden') return false;
    if (field.type === 'checkbox' || field.type === 'radio') return field.checked !== field.defaultChecked;

    return field.value.trim() !== (field.dataset.start ?? field.defaultValue).trim();
}

const isUnsaved = () => !!form && [...form.elements].some(isChanged) && contents(form) !== givenUp;

/** For leaving on the app's own account, such as when what the form was about is gone. */
export function giveUpForm() {
    if (form) givenUp = contents(form);
}

function mayLeave() {
    if (!isUnsaved()) return true;
    if (!window.confirm(question)) return false;
    giveUpForm();

    return true;
}

const stillHere = () => (givenUp = undefined);

/** Asks about this form from now on. What comes back stops that. */
export function watchForm(watched: HTMLFormElement, asks: string) {
    form = watched;
    question = asks;
    givenUp = undefined;

    return () => {
        if (form === watched) form = null;
    };
}

/** The same for a photo. */
export function watchPhoto(watched: MovingPhoto) {
    photo = watched;

    return () => {
        if (photo === watched) photo = null;
    };
}

function mayGoBack() {
    if (!mayLeave()) return false;
    if (!photo || photo.mayLeave()) return true;
    stillHere();

    return false;
}

/**
 * Back has already happened when the page hears of it, so staying means going forward again. Inertia must not notice
 * either move. A browser that can't say where it came from doesn't ask.
 */
function askOnBack() {
    const { navigation: places } = window as { navigation?: HistoryPlaces };
    let cameFrom: string | undefined;
    /** Where staying brings them. By name: a reload can stop the way there, and then the next Back is a new one. */
    let returningTo: string | undefined;

    places?.addEventListener('currententrychange', (event) => (cameFrom = (event as MovedEvent).from.key));
    window.addEventListener('popstate', (event) => {
        const arrived = !!returningTo && places?.currentEntry?.key === returningTo;
        returningTo = undefined;
        if (arrived) {
            event.stopImmediatePropagation();
        } else if (places && cameFrom && !mayGoBack()) {
            event.stopImmediatePropagation();
            returningTo = cameFrom;
            places.traverseTo(cameFrom);
        }
    });
}

/** Call it before the app starts, so it hears of Back before Inertia does. */
export function askBeforeLeaving() {
    askOnBack();
    let loadingFully = false;
    // Saving is never a `get`. An `async` one only refreshes the page they're on.
    router.on('before', (event) => {
        const { visit } = event.detail;
        if (visit.async) return;
        loadingFully = false;
        // Saving instead of leaving: if it's refused, they're still here.
        if (visit.method !== 'get') return stillHere();
        if (!mayLeave()) return false;
        // Another question, such as the one about a photo, can still keep them here.
        window.setTimeout(() => event.defaultPrevented && stillHere());
    });
    router.on('location', () => void (loadingFully = true));
    // The next page is there by now, or it couldn't be loaded.
    router.on('finish', ({ detail: { visit } }) => {
        if (visit.method === 'get' && !visit.async && !visit.interrupted && !loadingFully) stillHere();
    });
    window.addEventListener('beforeunload', (event) => {
        if (isUnsaved() || photo?.isMoving()) event.preventDefault();
    });
}
