import CopyId from '../../components/CopyId';
import { Link } from '@inertiajs/react';
import { useState } from 'react';
import {
    action,
    EditMetadata,
    MetadataForm,
    Missing,
    ArchiveButton,
    useArchiveFilter,
    useMetadataEditor,
} from '../../components/controls';
import type { Entry } from '../../types/controls';

type Definition = Entry & { archived: boolean };
type Props = {
    control: Entry;
    models: Definition[];
    conditions: Definition[];
    variants: Definition[];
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
                    {status === 'Archived' && <p>All combinations are suspended.</p>}
                    <Missing types={missing} />
                    {status === 'Ready' && (
                        <p>
                            Every combination of active models, conditions and evaluation variants is available without
                            registration. Ready describes configuration only. It does not confirm that evidence is
                            arriving.
                        </p>
                    )}
                </div>
                {control.hasEvidence && <EvidenceNotice archived={status === 'Archived'} />}
                <ArchiveButton url={`/controls/${control.id}`} kind="control" archived={status === 'Archived'} />
                {groups.map((group) => (
                    <DefinitionGroup key={group.path} {...group} url={`/controls/${control.id}/${group.path}`} />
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

function DefinitionGroup({
    title,
    entries,
    kind,
    hint,
    url,
}: {
    title: string;
    entries: Definition[];
    kind: string;
    hint: string;
    url: string;
}) {
    const { showArchived, activeCount, filter } = useArchiveFilter(
        title.toLowerCase(),
        entries,
        (entry) => entry.archived,
    );
    return (
        <section className="mb-4 rounded-2xl bg-white p-6 shadow-sm">
            <h2 className="flex justify-between gap-4 text-lg font-semibold">
                {title}
                <span>{activeCount}</span>
            </h2>
            <p className="mt-1 text-sm">{hint}</p>
            {filter}
            <ul>
                {entries.map((entry) => (
                    <DefinitionRow
                        key={entry.id}
                        entry={entry}
                        kind={kind}
                        url={`${url}/${entry.id}`}
                        showArchived={showArchived}
                    />
                ))}
            </ul>
            <AddDefinition kind={kind} url={url} />
        </section>
    );
}

function DefinitionRow({
    entry,
    kind,
    url,
    showArchived,
}: {
    entry: Definition;
    kind: string;
    url: string;
    showArchived: boolean;
}) {
    const { editing, editor } = useMetadataEditor({ kind, entry, url });
    if (entry.archived && !showArchived && !editing) return null;

    return (
        <li className="mt-3 border-t border-stone-200 pt-3">
            <strong>{entry.name}</strong>
            {entry.archived && <span className="ml-2 text-sm">Archived</span>}
            {entry.description && <p className="whitespace-pre-wrap">{entry.description}</p>}
            {editor}
            <CopyId id={entry.id} label={`${kind} ${entry.name}`} />
            {entry.hasEvidence && <EvidenceNotice archived={entry.archived} />}
            <ArchiveButton url={url} kind={kind} name={entry.name} archived={entry.archived} />
        </li>
    );
}

function EvidenceNotice({ archived }: { archived: boolean }) {
    return (
        <p className="mt-2 text-sm font-medium text-amber-900">
            Evidence prevents deletion.{' '}
            {archived ? 'Archiving preserves the evidence.' : 'Archive instead to keep the evidence.'}
        </p>
    );
}
