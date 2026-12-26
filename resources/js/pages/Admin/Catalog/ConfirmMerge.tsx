import { Form, Link } from '@inertiajs/react';

import { Button } from '@/components/ui/button';
import { AppLayout } from '@/layouts/app-layout';
import { availabilityNames, releaseKinds } from '@/lib/bourbon';
import { ageInSentence } from '@/lib/review';
import type { Release } from '@/types';
import type { Summary } from '@/types/admin';

type ReleaseLabel = Pick<Release, 'id' | 'kind' | 'label'>;

interface ConfirmMergeProps {
    entry: Summary;
    kept: Summary;
    new_aliases: string[];
    moved_releases: ReleaseLabel[];
    dropped_releases: Release[];
    /** How many have the entry that goes away on their shelf. */
    people: number;
    /** Why it can't go ahead. Usually empty. */
    problems: string[];
}

const linkStyle = 'inline-flex min-h-11 items-center text-primary underline';

function Bourbon({ heading, bourbon, testId }: { heading: string; bourbon: Summary; testId: string }) {
    return (
        <section data-testid={testId} className="min-w-0 rounded-md border bg-panel p-4 wrap-anywhere">
            <h2 className="text-sm font-medium text-muted-foreground">{heading}</h2>
            <p className="mt-1 text-lg font-medium">{bourbon.name}</p>
            <ul>
                <li>{bourbon.brand}</li>
                <li>{bourbon.distillery_name}</li>
                <li>{bourbon.proof} proof</li>
                <li className="first-letter:uppercase">{ageInSentence(bourbon.age_years)}</li>
            </ul>
        </section>
    );
}

function Changes({ title, items }: { title: string; items: string[] }) {
    if (items.length === 0) return null;

    return (
        <li>
            {title}
            <ul className="list-[circle] pl-6">
                {items.map((item) => (
                    <li key={item}>{item}</li>
                ))}
            </ul>
        </li>
    );
}

const inWords = ({ kind, label }: ReleaseLabel) => `${label} (${releaseKinds[kind].toLowerCase()})`;

/** A dropped release takes its proof and availability with it, so they're spelled out. */
function withFacts(release: Release) {
    const { proof, availability } = release;
    const facts = [
        proof && `${proof} proof`,
        availability && `availability: ${availabilityNames[availability].toLowerCase()}`,
    ].filter(Boolean);

    return [inWords(release), ...facts].join(', ');
}

export default function ConfirmMerge({
    entry,
    kept,
    new_aliases: names,
    moved_releases: moved,
    dropped_releases: dropped,
    people,
    problems,
}: ConfirmMergeProps) {
    // With the same name on both, the name alone doesn't say which one is meant.
    const sameName = entry.name === kept.name;
    const goes = sameName ? 'the one that goes away' : entry.name;
    const stays = sameName ? 'the one that stays' : kept.name;

    return (
        <AppLayout title={`Merge ${entry.name}`} tabBarAtEnd>
            <div className="max-w-2xl">
                <h1 className="mb-4 text-2xl font-medium">Merge these two?</h1>
                <div className="grid gap-4 sm:grid-cols-2">
                    <Bourbon heading="Goes away" bourbon={entry} testId="merge-from" />
                    <Bourbon heading="Stays" bourbon={kept} testId="merge-kept" />
                </div>
                {problems.length > 0 ? (
                    <div data-testid="merge-problems" className="mt-6">
                        <p className="font-medium text-destructive">These can't be merged yet.</p>
                        <p className="mt-1 wrap-anywhere">
                            Releases of {goes} would break a label rule on {stays}:
                        </p>
                        <ul className="my-3 list-disc pl-6 wrap-anywhere">
                            {problems.map((problem) => (
                                <li key={problem}>{problem}</li>
                            ))}
                        </ul>
                        <p>Fix or remove those releases first.</p>
                    </div>
                ) : (
                    <>
                        <h2 className="mt-6 text-lg font-medium">What happens</h2>
                        <ul data-testid="merge-plan" className="my-3 list-disc pl-6 wrap-anywhere">
                            <li>
                                {sameName ? 'The one that goes away' : entry.name} leaves the catalog. Only its names
                                and its releases carry over, not its proof, age or description.
                            </li>
                            <Changes title={`New other names for ${stays}:`} items={names} />
                            <Changes title={`Releases that move to ${stays}:`} items={moved.map(inWords)} />
                            <Changes
                                title={`Releases ${stays} already has. It keeps its own, and these go away:`}
                                items={dropped.map(withFacts)}
                            />
                            <li data-testid="merge-people">
                                {people === 0 && `Nobody has ${goes} on their shelf.`}
                                {people === 1 && `One person has ${goes} on their shelf. `}
                                {people > 1 && `${people} people have ${goes} on their shelf. `}
                                {people > 0 && `It becomes ${stays} there, and their bottles and ratings move along.`}
                            </li>
                        </ul>
                        <p className="mb-4 font-medium">This can't be undone.</p>
                        <Form
                            action={`/admin/catalog/${entry.id}/merge/${kept.id}`}
                            method="post"
                            data-testid="merge-form"
                        >
                            {({ processing }) => (
                                <>
                                    <input type="hidden" name="shown_version" value={entry.version} />
                                    <input type="hidden" name="shown_kept_version" value={kept.version} />
                                    <Button
                                        type="submit"
                                        size="touch"
                                        variant="destructive"
                                        disabled={processing}
                                        data-testid="merge"
                                    >
                                        {processing ? 'Merging…' : 'Merge them'}
                                    </Button>
                                </>
                            )}
                        </Form>
                    </>
                )}
                <Link href={`/admin/catalog/${entry.id}`} className={`mt-4 ${linkStyle}`}>
                    {problems.length > 0 ? 'Back to the entry' : 'Keep both'}
                </Link>
            </div>
        </AppLayout>
    );
}
