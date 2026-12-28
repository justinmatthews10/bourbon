import { execFileSync } from 'node:child_process';
import type { Page } from '@playwright/test';

import { logIn, newAccount, signUpNew } from './support';

/**
 * Straight into the test database, for what a test needs but isn't about. `:'name'` is one of `values`, which psql
 * writes safely.
 */
export function sql(query: string, values: Record<string, string> = {}) {
    const variables = Object.entries(values).flatMap(([name, value]) => ['-v', `${name}=${value}`]);

    return execFileSync(
        'psql',
        [process.env.E2E_DATABASE_URL!, '--no-psqlrc', '-qAt', '-v', 'ON_ERROR_STOP=1', ...variables],
        { input: query, encoding: 'utf8' },
    ).trim();
}

/** Makes two people friends without the pages for it, by their emails. The first one asked. */
export function befriend(one: string, other: string) {
    sql(
        `insert into friendships (low_user_id, high_user_id, asked_by, state, created_at, updated_at)
        select least(one.id, other.id), greatest(one.id, other.id), one.id, 'accepted', now(), now()
        from users one, users other where one.email = :'one' and other.email = :'other'`,
        { one, other },
    );
}

export const userId = (email: string) => sql("select id from users where email = :'email'", { email });

/** A username no other test uses. */
export const newUsername = () => `t_${crypto.randomUUID().replaceAll('-', '').slice(0, 16)}`;

/** Someone new with a username, logged in on this page. */
export async function signUpWithUsername(page: Page, username = newUsername()) {
    const account = newAccount();
    await signUpNew(page, account);
    sql("update users set username = :'username' where email = :'email'", { username, email: account.email });

    return { ...account, username };
}

/** Three seeded friends of `demo@example.test` (database/seeders/friends.rs). Look, but change nothing of theirs. */
export const demoFriends = { robin: 'robin@example.test', kim: 'kim@example.test', lee: 'lee@example.test' };

export const logInWithFriends = (page: Page) => logIn(page, 'demo@example.test');
