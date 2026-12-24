import { Link } from '@inertiajs/react';

type Entry = { id: string; name: string };
type Props = {
    control: Entry & { description: string | null };
    models: Entry[];
    conditions: Entry[];
    variants: Entry[];
};

export default function Show({ control, models, conditions, variants }: Props) {
    const groups = [
        { title: 'Models', entries: models },
        { title: 'Conditions', entries: conditions },
        { title: 'Evaluation variants', entries: variants },
    ];
    return (
        <div className="min-h-screen bg-[#f6f5f0] text-[#192f38]">
            <main className="mx-auto max-w-3xl px-5 py-9 wrap-anywhere">
                <Link className="font-semibold text-[#15695f] underline" href="/">
                    Controls
                </Link>
                <h1 className="mt-7 font-serif text-4xl">{control.name}</h1>
                {control.description && <p className="mt-3 whitespace-pre-wrap">{control.description}</p>}
                <div className="my-6 rounded-xl bg-amber-100 px-5 py-4 text-amber-950">
                    <strong>Incomplete</strong>
                    <p>Missing a model</p>
                </div>
                {groups.map(({ title, entries }) => (
                    <section key={title} className="mb-4 rounded-2xl bg-white p-6 shadow-sm">
                        <h2 className="flex justify-between gap-4 text-lg font-semibold">
                            {title}
                            <span>{entries.length}</span>
                        </h2>
                        <ul>
                            {entries.map((entry) => (
                                <li key={entry.id} className="mt-3 border-t border-stone-200 pt-3">
                                    {entry.name}
                                </li>
                            ))}
                        </ul>
                    </section>
                ))}
            </main>
        </div>
    );
}
