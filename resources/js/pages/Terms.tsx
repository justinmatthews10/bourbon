import { Contact, Section, TextLayout } from '@/layouts/text-layout';
import { useAppName } from '@/lib/app-name';

export default function Terms({ contact }: { contact: string | null }) {
    const name = useAppName();

    return (
        <TextLayout title="Terms" updated="December 28, 2026">
            <p className="mt-4">
                {name} is a personal project run by one person, not a company. “We” on this page means that person. By
                making an account, you agree to what's below.
            </p>

            <Section title="Who can use it">
                <p>You must be 21 or older. Use your real date of birth, and keep your login to yourself.</p>
            </Section>

            <Section title="What it's for">
                <ul>
                    <li>It's free, and for your own personal use: keeping track of whiskey you own, taste or want.</li>
                    <li>We don't sell alcohol, and you can't buy, sell or trade it here.</li>
                </ul>
            </Section>

            <Section title="What you add">
                <ul>
                    <li>
                        Your stash, ratings and notes stay yours. We use them only to run {name} for you, and to show
                        your friends what you share with them.
                    </li>
                    <li>
                        When you suggest a whiskey, we may edit it, turn it down, or add it to the catalog for everyone.
                        It stays there if you leave.
                    </li>
                    <li>Only add things you're allowed to share, and nothing that's against the law.</li>
                </ul>
            </Section>

            <Section title="Friends">
                <ul>
                    <li>
                        You choose who your friends are and what they see. The privacy page lists it. They can remember
                        or copy what they saw, also after you stop sharing.
                    </li>
                    <li>What friends share with you is meant for you. Ask them before you pass it on.</li>
                    <li>Your username is seen by others, so don't pretend to be someone else with it.</li>
                </ul>
            </Section>

            <Section title="Please don't">
                <ul>
                    <li>try to get into someone else's account or data</li>
                    <li>bother people with requests they don't want</li>
                    <li>try to break {name}, overload it or get around its limits</li>
                </ul>
                <p>We may close an account that does.</p>
            </Section>

            <Section title="No promises">
                <ul>
                    <li>
                        We offer {name} as it is, without any warranty. It can have mistakes, be down, lose data, change
                        or stop.
                    </li>
                    <li>Facts in the catalog can be wrong or out of date. The bottle's own label comes first.</li>
                    <li>Download your data from your profile page now and then, so you have your own copy.</li>
                    <li>As far as the law allows, we aren't responsible for loss or damage from using {name}.</li>
                </ul>
            </Section>

            <Section title="Changes and leaving">
                <p>
                    We may change these terms, and then we change the date at the top. You can stop at any time and
                    delete your account on your profile page. Your username and friends go with it.
                </p>
            </Section>

            <Contact email={contact} />
        </TextLayout>
    );
}
