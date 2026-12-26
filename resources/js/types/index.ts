export interface User {
    name: string;
    email: string;
}

declare module '@inertiajs/core' {
    export interface InertiaConfig {
        sharedPageProps: {
            auth: { user: User | null };
        };
    }
}
