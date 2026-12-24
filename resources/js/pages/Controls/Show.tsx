import CopyId from '../../components/CopyId';
import { Link } from '@inertiajs/react';
import { useState } from 'react';
import { action, EditMetadata, MetadataForm, Missing } from '../../components/controls';
import type { Entry } from '../../types/controls';

type Props = {
    control: Entry;
    models: Entry[];
    conditions: Entry[];
    variants: Entry[];
    status: string;
    missing: string[];
};

export default function Show({ control, models, conditions, variants, status, missing }: Props) {
    const groups = [
        {
            title: 'Models',
            kind: 'model',
            path: 'models',
            entries: models,
            hint: 'Add a separate model for each strategy or setting your external system runs.',
        },
        {
            title: 'Conditions',
            kind: 'condition',
            path: 'conditions',
            entries: conditions,
            hint: 'Conditions can overlap. Your external system decides which apply.',
        },
        {
            title: 'Evaluation variants',
            kind: 'evaluation variant',
            path: 'variants',
            entries: variants,
            hint: 'Each variant sets a common evaluation standard across all models and conditions.',
        },
    ];
    return (
        <div className="min-h-screen bg-[#f6f5f0] text-[#192f38]">
            <main className="mx-auto max-w-3xl px-5 py-9 wrap-anywhere">
                <Link className="font-semibold text-[#15695f] underline" href="/">
                    Controls
                </Link>
                <h1 className="mt-7 font-serif text-4xl">{control.name}</h1>
                {control.description && <p className="mt-3 whitespace-pre-wrap">{control.description}</p>}
                <EditMetadata
                    key={`edit-${control.id}`}
                    kind="control"
                    entry={control}
                    url={`/controls/${control.id}`}
                />
                <CopyId key={`copy-${control.id}`} id={control.id} label={`control ${control.name}`} />
                <div
                    aria-live="polite"
                    className={`my-6 rounded-xl px-5 py-4 ${status === 'Ready' ? 'bg-teal-100 text-teal-950' : 'bg-amber-100 text-amber-950'}`}
                >
                    <strong>{status}</strong>
                    <Missing types={missing} />
                    {status === 'Ready' && (
                        <p>
                            Every combination of active models, conditions and evaluation variants is available without
                            registration. Ready describes configuration only. It does not confirm that evidence is
                            arriving.
                        </p>
                    )}
                </div>
                {groups.map(({ title, entries, kind, path, hint }) => (
                    <section key={path} className="mb-4 rounded-2xl bg-white p-6 shadow-sm">
                        <h2 className="flex justify-between gap-4 text-lg font-semibold">
                            {title}
                            <span>{entries.length}</span>
                        </h2>
                        <p className="mt-1 text-sm">{hint}</p>
                        <ul>
                            {entries.map((entry) => (
                                <li key={entry.id} className="mt-3 border-t border-stone-200 pt-3">
                                    <strong>{entry.name}</strong>
                                    {entry.description && <p className="whitespace-pre-wrap">{entry.description}</p>}
                                    <EditMetadata
                                        kind={kind}
                                        entry={entry}
                                        url={`/controls/${control.id}/${path}/${entry.id}`}
                                    />
                                    <CopyId id={entry.id} label={`${kind} ${entry.name}`} />
                                </li>
                            ))}
                        </ul>
                        <AddDefinition kind={kind} url={`/controls/${control.id}/${path}`} />
                    </section>
                ))}
            </main>
        </div>
    );
}

function AddDefinition({ kind, url }: { kind: string; url: string }) {
    const [creating, setCreating] = useState(false);
    return (
        <div className="mt-4">
            {creating ? (
                <MetadataForm kind={kind} url={url} close={() => setCreating(false)} />
            ) : (
                <button type="button" className={action} onClick={() => setCreating(true)}>
                    Add {kind}
                </button>
            )}
        </div>
    );
}
