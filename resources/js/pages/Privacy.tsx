import { usePage } from '@inertiajs/react';

import { Contact, Section, TextLayout } from '@/layouts/text-layout';
import { useAppName } from '@/lib/app-name';

/** Every sentence here is a promise about the code. Whoever changes what is kept, sent or deleted changes this too. */
export default function Privacy({ contact }: { contact: string | null }) {
    const name = useAppName();
    const { photos } = usePage().props;

    return (
        <TextLayout title="Privacy" updated="December 31, 2026">
            <p className="mt-4">
                {name} is a personal project run by one person, not a company. “We” on this page means that person. This
                page says what we keep about you, why, and how to get rid of it.
            </p>

            <Section title="What we keep">
                <ul>
                    <li>
                        <strong className="font-medium">Your account:</strong> your name, email and date of birth, and a
                        username if you pick one. We ask for your date of birth to check that you're 21 or older.
                    </li>
                    <li>
                        <strong className="font-medium">Your password,</strong> if you have one, in a scrambled form
                        that we can't read.
                    </li>
                    <li>
                        <strong className="font-medium">Your stash:</strong> your wishlist, your bottles with what you
                        paid, where and when, and your own value if you add one, and your ratings, flavors and notes.
                    </li>
                    <li>
                        <strong className="font-medium">Your friends:</strong> who they are, requests you sent or got,
                        also declined ones, who you blocked, what you chose to share, and when you last opened Friends.
                    </li>
                    {photos && (
                        <li>
                            <strong className="font-medium">Your bottle photos.</strong> Hidden details, such as where a
                            photo was taken, are removed before it's sent to us.
                        </li>
                    )}
                    <li>
                        <strong className="font-medium">Your suggestions:</strong> the whiskeys you suggest for the
                        catalog.
                    </li>
                    <li>
                        <strong className="font-medium">Your visits:</strong> your internet address (IP address), the
                        kind of browser you use and when you were last here. This keeps you logged in and helps us stop
                        people who guess passwords.
                    </li>
                    <li>
                        <strong className="font-medium">Phone app logins,</strong> if you use a phone app with your
                        account: a scrambled copy of each login. It stops working after 90 days.
                    </li>
                </ul>
            </Section>

            <Section title="If you use Google to log in">
                <p>
                    Google tells us your name, your email and a number that stands for your Google account. We keep
                    those and use them only to make your account and log you in. We don't keep anything else Google
                    sends, such as your picture, and we never see your Google password.
                </p>
            </Section>

            <Section title="Cookies">
                <p>
                    We use cookies only to keep you logged in, to protect forms from misuse, to know your time zone, so
                    “Today” in your friends' news is your today, and to remember if you chose light or dark. If you tick
                    “Keep me logged in”, that cookie lasts up to 400 days. Your browser also remembers small things for
                    us, such as whether you like your stash as a list or a grid. There are no ads and no tracking.
                </p>
            </Section>

            <Section title="Who can see it">
                <ul>
                    <li>
                        Friends see what's listed below. You're friends once one of you asked and the other accepted.
                        Nobody else who uses {name} can see your stash, wishlist or notes.
                    </li>
                    <li>
                        If you suggest a whiskey, admins see your name next to it. Once it's approved, everyone sees the
                        whiskey, but not your name.
                    </li>
                    <li>
                        The person who runs {name} can open the database and the backups, and so see what's in them.
                    </li>
                    <li>We don't sell your data or give it to advertisers.</li>
                </ul>
            </Section>

            <Section title="What friends can see">
                <ul>
                    <li>
                        <strong className="font-medium">Always:</strong> your name and username.
                    </li>
                    <li>
                        <strong className="font-medium">Your stash,</strong> unless you turn it off: the whiskeys you
                        own or tasted, how many, your stars and flavors, and stats made from those.
                    </li>
                    <li>
                        <strong className="font-medium">Your wishlist,</strong> unless you turn it off.
                    </li>
                    <li>
                        <strong className="font-medium">Your written notes,</strong> only if you turn them on. That
                        includes notes you wrote earlier. Friends see them only while they can see your stash.
                    </li>
                    <li>
                        <strong className="font-medium">Your news</strong> from the last 90 days, from what you share:
                        which whiskeys you rated or added and what went on your wishlist, with the day you entered it. A
                        rating also shows the day you tasted it, if that was another day.
                    </li>
                    <li>
                        <strong className="font-medium">Never:</strong> prices, your own value for a bottle, stores,
                        when you bought, opened or finished a bottle, your finished bottles{photos && ', your photos'},
                        your email, your date of birth, or whiskeys that aren't approved for the catalog. A whiskey with
                        only finished bottles shows as Tasted.
                    </li>
                </ul>
                <p>
                    Without a username, nobody can find you or ask you. With one, anyone with an account can find the
                    username, but not your name or email. Whoever you ask to be friends sees your name and username.
                </p>
                <p>
                    You choose what friends see on the page “What friends see”, under Friends. Turning something off,
                    removing a friend or blocking someone counts from the next page they open. We don't tell people that
                    you declined, removed or blocked them.
                </p>
            </Section>

            <Section title="Companies that help run it">
                <ul>
                    <li>
                        <strong className="font-medium">Google Cloud</strong> runs the app in the United States. It also
                        logs each visit: the page, the time, your internet address and your browser.
                    </li>
                    <li>
                        <strong className="font-medium">Neon</strong> holds the database in the United States.
                    </li>
                    <li>
                        <strong className="font-medium">Cloudflare</strong> holds the backups
                        {photos && ' and the photos'}.
                    </li>
                    <li>
                        <strong className="font-medium">Have I Been Pwned</strong> helps us refuse passwords that have
                        leaked elsewhere. When you choose a password, we send it 5 characters of a scrambled version,
                        never the password or who you are.
                    </li>
                </ul>
            </Section>

            <Section title="How long we keep it">
                <ul>
                    <li>Your account and stash: until you delete them.</li>
                    <li>
                        Your friends: until one of you removes or blocks the other, or deletes their account. A block:
                        until you undo it. We keep a request you declined, so the same person's next one isn't shown to
                        you.
                    </li>
                    <li>
                        Your visits: a visit ends after 2 hours without activity, and we delete its record some time
                        after that. Google's log keeps its lines for 30 days.
                    </li>
                    <li>
                        Backups: we copy the database every night and delete each copy after 31 days.
                        {photos && " Photos aren't in the backups."} Neon also keeps the last 6 hours of changes, in
                        case something breaks.
                    </li>
                </ul>
            </Section>

            <Section title="Download, change or delete it">
                <ul>
                    <li>
                        <strong className="font-medium">Download:</strong> your profile page has files with your stash,
                        bottles, ratings and notes. Your username and friends aren't in them.
                    </li>
                    <li>
                        <strong className="font-medium">Change:</strong> you can change your name on your profile page,
                        and your username and what friends see under Friends. To change your email or date of birth,
                        write to us.
                    </li>
                    <li>
                        <strong className="font-medium">Delete:</strong> your profile page has “Delete account”. It
                        deletes your account and stash{photos && ', with your photos,'} right away, and your username,
                        friends, requests and blocks with them. Friends can't see anything of yours after that, and
                        someone else can take the username. Backups keep a copy for about a month. Whiskeys you
                        suggested stay, without your name.
                    </li>
                </ul>
            </Section>

            <Section title="Changes to this page">
                <p>When what we keep or do changes, we change this page and the date at the top.</p>
            </Section>

            <Contact email={contact} />
        </TextLayout>
    );
}
