import { usePage } from '@inertiajs/react';

/** The app's name, from the server's `APP_NAME`. The only place for the hosted one is `bin/project.sh`. */
export const useAppName = () => usePage().props.app_name;

/** What the browser's tab says. */
export function usePageTitle(title: string) {
    return `${title} - ${useAppName()}`;
}
