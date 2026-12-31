import { ChangeButton } from '@/components/add-friend';
import { PersonMenu } from '@/components/person-menu';
import type { FriendRequest } from '@/types/friends';

function Request({ request: { id, person_id: personId, name, username, shown } }: { request: FriendRequest }) {
    const answer = (choice: 'accept' | 'decline') => ({
        method: 'put' as const,
        address: `/friends/requests/${id}`,
        data: { answer: choice },
    });

    return (
        <li
            data-testid="request"
            className="flex flex-wrap items-center gap-x-4 gap-y-2.5 border-t p-3 first:border-t-0"
        >
            <div className="min-w-0 flex-[1_1_180px]">
                <p className="font-medium wrap-anywhere">{name} asked to be friends</p>
                {username && <p className="text-sm wrap-anywhere text-muted-foreground">@{username}</p>}
            </div>
            <div className="flex items-center gap-2">
                <ChangeButton {...answer('accept')} aria-label={`Accept ${name}`}>
                    Accept
                </ChangeButton>
                <ChangeButton {...answer('decline')} variant="outline" aria-label={`Decline ${name}`}>
                    Decline
                </ChangeButton>
                <PersonMenu id={personId} name={name} shown={shown} />
            </div>
        </li>
    );
}

/** People who asked, with Accept and Decline (story 8.2), and Block in the menu (story 8.3). */
export function FriendRequests({ requests }: { requests: FriendRequest[] }) {
    if (requests.length === 0) return null;

    return (
        <section aria-labelledby="requests" data-testid="requests" className="rounded-lg border-2 bg-panel">
            <h2 id="requests" className="sr-only">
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
