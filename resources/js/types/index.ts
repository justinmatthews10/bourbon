export interface User {
    name: string;
    email: string;
}

declare module '@inertiajs/core' {
    export interface InertiaConfig {
        sharedPageProps: {
            auth: { user: User | null; admin: boolean };
            /** A one-time message from the page before, such as why Google login didn't work. */
            status: string | null;
        };
    }
}
