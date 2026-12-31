import { useId, useState } from 'react';

import { ChangeButton } from '@/components/add-friend';
import { Icon, iconButton } from '@/components/icon';
import { RequestProblem } from '@/components/request-problem';
import { Button } from '@/components/ui/button';
import { useAnswerDialog } from '@/lib/answer-dialog';

interface PersonMenuProps {
    id: number;
    name: string;
    /** What came with them, so a block counts even if they ended it since. */
    shown: string;
    /** Otherwise it's someone who asked, and there's only Block. */
    isFriend?: boolean;
}

type Choice = 'Remove' | 'Block';

/** The three dots beside someone's name: Remove and Block, away from anything tapped by accident. Both still ask first. */
export function PersonMenu({ id, name, shown, isFriend = false }: PersonMenuProps) {
    const heading = useId();
    const text = useId();
    const [asking, setAsking] = useState<Choice | null>(null);
    const { dialog, opener, open, show, close, closed, onSending } = useAnswerDialog();

    const afterRemove =
        "Neither of you sees the other's stash, wishlist or news anymore. They aren't told. Either of you can ask again.";
    const choices: { choice: Choice; label: string; explained: string }[] = [
        ...(isFriend
            ? [
                  {
                      choice: 'Remove' as const,
                      label: 'Remove friend',
                      explained: afterRemove,
                  },
              ]
            : []),
        {
            choice: 'Block',
            label: 'Block',
            explained: isFriend
                ? "Also stops them from finding or asking you. They aren't told."
                : "Their request goes away. They can't find you or ask you, and they aren't told.",
        },
    ];
    const lost = {
        Remove: afterRemove,
        Block: `${isFriend ? "You're no longer friends then: neither of you sees the other's stash, wishlist or news." : 'Their request goes away.'} They can't find you or ask you. They aren't told. You can unblock them under What friends see.`,
    };
    const change = {
        Remove: { method: 'delete' as const, address: `/friends/${id}` },
        Block: { method: 'post' as const, address: '/friends/blocks', data: { person: id, shown } },
    };

    return (
        <>
            <button
                ref={opener}
                type="button"
                aria-label={`More about ${name}`}
                aria-haspopup="dialog"
                data-testid="person-menu"
                onClick={show}
                className={iconButton}
            >
                <Icon name="more" stroke={3.5} className="size-5.5" />
            </button>
            <dialog
                ref={dialog}
                role={asking ? 'alertdialog' : undefined}
                aria-labelledby={heading}
                aria-describedby={asking ? text : undefined}
                data-testid="person-menu-dialog"
                onClose={() => {
                    setAsking(null);
                    closed();
                }}
                // Only the area around it is the dialog itself.
                onClick={(event) => event.target === event.currentTarget && close()}
                className="mx-auto mt-auto mb-0 w-full max-w-[720px] overflow-y-auto rounded-t-lg border-2 border-b-0 bg-panel text-foreground backdrop:bg-black/60 lg:m-auto lg:max-w-md lg:rounded-lg lg:border-b-2"
            >
                {open && (
                    <div className="p-4 pb-[calc(1rem+env(safe-area-inset-bottom))]">
                        <div className="flex min-h-11 items-center gap-3">
                            <h2 id={heading} className="min-w-0 flex-1 text-lg font-medium wrap-anywhere">
                                {asking ? `${asking} ${name}?` : name}
                            </h2>
                            {!asking && (
                                <Button type="button" variant="ghost" size="touch" onClick={close}>
                                    Close
                                </Button>
                            )}
                        </div>
                        {/* The page behind can't be read while this is open, so a failed try is explained here too. */}
                        <RequestProblem />
                        {asking ? (
                            <>
                                <p id={text} className="mt-2 mb-5 wrap-anywhere">
                                    {lost[asking]}
                                </p>
                                <div className="flex flex-wrap gap-3">
                                    {/* First, and with focus: it changes nothing. */}
                                    <Button autoFocus type="button" variant="outline" size="touch" onClick={close}>
                                        Cancel
                                    </Button>
                                    <ChangeButton
                                        {...change[asking]}
                                        onSending={onSending}
                                        variant="destructive"
                                        data-testid="confirm"
                                    >
                                        {asking}
                                    </ChangeButton>
                                </div>
                            </>
                        ) : (
                            <ul className="mt-2">
                                {choices.map(({ choice, label, explained }) => (
                                    <li key={choice} className="border-t">
                                        <button
                                            type="button"
                                            onClick={() => setAsking(choice)}
                                            className="block min-h-16 w-full py-3 text-left focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-ring"
                                        >
                                            <span className="block font-medium text-destructive">{label}</span>
                                            <span className="block text-sm text-muted-foreground">{explained}</span>
                                        </button>
                                    </li>
                                ))}
                            </ul>
                        )}
                    </div>
                )}
            </dialog>
        </>
    );
}
