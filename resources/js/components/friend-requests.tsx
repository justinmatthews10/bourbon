import { ChangeButton } from '@/components/add-friend';
import { BlockButton } from '@/components/friend-list';
import type { FriendRequest } from '@/types/friends';

function Request({ request: { id, person_id: personId, name, username, shown } }: { request: FriendRequest }) {
    const answer = (choice: 'accept' | 'decline') => ({
        method: 'put' as const,
        address: `/friends/requests/${id}`,
        data: { answer: choice },
    });

    return (
        <li data-testid="request" className="border-t py-3 first:border-t-0 last:pb-0">
            <p className="font-medium wrap-anywhere">{name}</p>
            {username && <p className="text-sm wrap-anywhere text-muted-foreground">{username}</p>}
            <div className="mt-2 flex flex-wrap gap-2">
                <ChangeButton {...answer('accept')} aria-label={`Accept ${name}`}>
                    Accept
                </ChangeButton>
                <ChangeButton {...answer('decline')} variant="outline" aria-label={`Decline ${name}`}>
                    Decline
                </ChangeButton>
                <BlockButton id={personId} name={name} shown={shown} />
            </div>
        </li>
    );
}

/** People who asked, with Accept and Decline (story 8.2), and Block (story 8.3). */
export function FriendRequests({ requests }: { requests: FriendRequest[] }) {
    if (requests.length === 0) return null;

    return (
        <section data-testid="requests" className="rounded-lg border-2 bg-panel p-4">
            <h2 className="text-lg font-medium">
                {requests.length === 1 ? '1 request' : `${requests.length} requests`}
            </h2>
            <ul>
                {requests.map((request) => (
                    <Request key={request.id} request={request} />
                ))}
            </ul>
        </section>
    );
}
