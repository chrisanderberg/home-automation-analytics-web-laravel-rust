import CopyId from '../../components/CopyId';
import { Link, router, useForm } from '@inertiajs/react';
import { useContext, useId, useRef, useState } from 'react';
import {
    action,
    EditMetadata,
    MetadataForm,
    Missing,
    MissingEntry,
    type MissingHandler,
    useMissingEntry,
    ArchiveButton,
    useArchiveFilter,
} from '../../components/controls';
import type { Entry } from '../../types/controls';

type Definition = Entry & { archived: boolean };
type Props = {
    control: Entry;
    impact: string;
    models: Definition[];
    conditions: Definition[];
    variants: Definition[];
    status: string;
    missing: string[];
};

export default function Show({ control, models, conditions, variants, status, missing, impact }: Props) {
    const [editingControl, setEditingControl] = useState(false);
    const { missing: retired, onHttpException } = useMissingEntry();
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
                <Link className="ml-5 font-semibold text-[#15695f] underline" href={`/controls/${control.id}/evidence`}>
                    Evidence
                </Link>
                <Link className="ml-5 font-semibold text-[#15695f] underline" href={`/controls/${control.id}/rankings`}>
                    Rankings
                </Link>
                <Link className="ml-5 font-semibold text-[#15695f] underline" href={`/controls/${control.id}/compare`}>
                    Compare
                </Link>
                <h1 className="mt-7 font-serif text-4xl">{control.name}</h1>
                {control.description && <p className="mt-3 whitespace-pre-wrap">{control.description}</p>}
                <MissingEntry value={onHttpException}>
                    {retired && !editingControl ? (
                        <p role="alert">This control was deleted. Its identifier is permanently retired.</p>
                    ) : (
                        <EditMetadata
                            retired={retired}
                            key={`edit-${control.id}`}
                            editing={editingControl}
                            edit={() => setEditingControl(true)}
                            close={() => setEditingControl(false)}
                            kind="control"
                            entry={control}
                            url={`/controls/${control.id}`}
                        />
                    )}
                    {!retired && (
                        <>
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
                                        Every combination of active models, conditions and evaluation variants is
                                        available without registration. Ready describes configuration only. It does not
                                        confirm that evidence is arriving.
                                    </p>
                                )}
                            </div>
                            {control.hasEvidence && <EvidenceNotice archived={status === 'Archived'} />}
                            <ArchiveButton
                                url={`/controls/${control.id}`}
                                kind="control"
                                archived={status === 'Archived'}
                            />
                            <DeleteControl
                                control={control}
                                impact={impact}
                                counts={groups
                                    .map(
                                        ({ entries, kind }) =>
                                            `${entries.length} ${kind}${entries.length === 1 ? '' : 's'}`,
                                    )
                                    .join(', ')}
                            />
                        </>
                    )}
                    {groups.map((group) => (
                        <DefinitionGroup
                            retired={retired}
                            key={group.path}
                            {...group}
                            url={`/controls/${control.id}/${group.path}`}
                        />
                    ))}
                </MissingEntry>
            </main>
        </div>
    );
}

function AddDefinition({ kind, url, retired }: { kind: string; url: string; retired: boolean }) {
    const [creating, setCreating] = useState(false);
    if (retired && !creating) return null;
    return (
        <div className="mt-4">
            {creating ? (
                <MetadataForm retired={retired} kind={kind} url={url} close={() => setCreating(false)} />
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
    entries: definitions,
    retired: controlRetired,
    kind,
    hint,
    url,
}: {
    title: string;
    entries: Definition[];
    retired: boolean;
    kind: string;
    hint: string;
    url: string;
}) {
    const [drafts, setDrafts] = useState<Definition[]>([]);
    const entries = controlRetired ? [] : definitions;
    const current = new Set(entries.map((entry) => entry.id));
    const retired = drafts.filter((draft) => !current.has(draft.id));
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
                {[...entries, ...retired].map((entry) => (
                    <DefinitionRow
                        key={entry.id}
                        entry={entry}
                        kind={kind}
                        url={`${url}/${entry.id}`}
                        showArchived={showArchived}
                        retired={!current.has(entry.id)}
                        editing={drafts.some((draft) => draft.id === entry.id)}
                        edit={() => setDrafts([...drafts, entry])}
                        close={() => setDrafts((open) => open.filter((draft) => draft.id !== entry.id))}
                    />
                ))}
            </ul>
            <AddDefinition retired={controlRetired} kind={kind} url={url} />
        </section>
    );
}

function DefinitionRow({
    entry,
    kind,
    url,
    showArchived,
    retired: removed,
    editing,
    edit,
    close,
}: {
    entry: Definition;
    kind: string;
    url: string;
    showArchived: boolean;
    retired: boolean;
    editing: boolean;
    edit: () => void;
    close: () => void;
}) {
    const onMissingControl = useContext(MissingEntry);
    const { missing, onHttpException } = useMissingEntry(() => {
        router.reload({ onHttpException: onMissingControl });
    });
    const retired = removed || missing;
    const { deleting, deletion } = useDefinitionDeletion({ entry, kind, url, onHttpException });
    if (retired && !editing) return null;
    if (entry.archived && !showArchived && !editing && !deleting) return null;

    return (
        <li className="mt-3 border-t border-stone-200 pt-3">
            <strong>{entry.name}</strong>
            {entry.archived && <span className="ml-2 text-sm">Archived</span>}
            {entry.description && <p className="whitespace-pre-wrap">{entry.description}</p>}
            <MissingEntry value={onHttpException}>
                <EditMetadata
                    kind={kind}
                    entry={entry}
                    url={url}
                    editing={editing}
                    edit={edit}
                    close={close}
                    retired={retired}
                />
                {!retired && (
                    <>
                        <CopyId id={entry.id} label={`${kind} ${entry.name}`} />
                        {entry.hasEvidence && <EvidenceNotice archived={entry.archived} />}
                        <ArchiveButton url={url} kind={kind} name={entry.name} archived={entry.archived} />
                        {deletion}
                    </>
                )}
            </MissingEntry>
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

type DeletionProps = { control: Entry; impact: string; counts: string };

function DeleteControl({ control, impact, counts }: DeletionProps) {
    const [review, setReview] = useState<string | null>(null);
    if (review === null || control.hasEvidence) {
        return (
            <button
                type="button"
                className="block py-3 font-semibold text-red-800 underline disabled:opacity-60"
                disabled={control.hasEvidence}
                onClick={() => setReview(impact)}
            >
                Delete control
            </button>
        );
    }
    return (
        <ConfirmDeletion
            key={impact}
            control={control}
            impact={impact}
            counts={counts}
            changed={review !== impact}
            cancel={() => setReview(null)}
        />
    );
}

function ConfirmDeletion({
    control,
    impact,
    counts,
    changed,
    cancel,
}: DeletionProps & { changed: boolean; cancel: () => void }) {
    const onHttpException = useContext(MissingEntry);
    const form = useForm({ name: '', impact });
    const errorId = useId();
    const error = form.errors.name || form.errors.impact;
    const ready = form.data.name === control.name && !form.processing;
    return (
        <form
            className="my-4 space-y-3 rounded-xl border border-red-300 bg-white p-5"
            onSubmit={(event) => {
                event.preventDefault();
                if (ready) form.delete(`/controls/${control.id}`, { preserveScroll: 'errors', onHttpException });
            }}
        >
            <h2 className="text-xl font-semibold">Delete {control.name}?</h2>
            {changed && (
                <p role="alert" className="font-semibold text-red-800">
                    The experiment changed. Review the updated impact and confirm again.
                </p>
            )}
            <p>
                This will delete the control and all its definitions, including archived entries, and permanently retire
                every identifier.
            </p>
            <p className="font-semibold">{counts}</p>
            <label className="block">
                Type {control.name} to confirm
                <input
                    autoComplete="off"
                    aria-required="true"
                    aria-invalid={!!error}
                    aria-describedby={error ? errorId : undefined}
                    autoCapitalize="off"
                    className="mt-2 block w-full rounded-lg border p-3"
                    value={form.data.name}
                    onChange={(event) => form.setData('name', event.target.value)}
                />
            </label>
            {error && (
                <p id={errorId} role="alert">
                    {error}
                </p>
            )}
            <div className="flex flex-wrap gap-3">
                <button type="button" className="px-4 py-3 underline" disabled={form.processing} onClick={cancel}>
                    Cancel
                </button>
                <button
                    type="submit"
                    className="rounded-xl bg-red-800 px-4 py-3 font-semibold text-white disabled:opacity-50"
                    disabled={!ready}
                >
                    Permanently delete control
                </button>
            </div>
        </form>
    );
}

function useDefinitionDeletion({
    entry,
    kind,
    url,
    onHttpException,
}: {
    entry: Definition;
    kind: string;
    url: string;
    onHttpException: MissingHandler;
}) {
    const [confirming, setConfirming] = useState(false);
    const dialog = useRef<HTMLDialogElement>(null);
    const title = useId();
    const warning = useId();
    const form = useForm({ confirmed: true, id: entry.id, revision: entry.revision });
    const label = `Delete ${kind} ${entry.name}`;
    const error = form.errors.revision || form.errors.id;
    const deletion = (
        <>
            <button
                type="button"
                className="min-h-11 cursor-pointer font-semibold text-red-800 underline disabled:cursor-not-allowed disabled:opacity-60"
                aria-label={label}
                disabled={entry.hasEvidence || form.processing}
                onClick={() => {
                    setConfirming(true);
                    form.clearErrors();
                    form.setData('revision', entry.revision);
                    dialog.current?.showModal();
                }}
            >
                Delete {kind}
            </button>
            {error && (
                <p role="alert" className="text-red-800">
                    {error}
                </p>
            )}
            <dialog
                ref={dialog}
                onClose={() => {
                    setConfirming(false);
                    form.clearErrors('confirmed');
                }}
                aria-labelledby={title}
                aria-describedby={warning}
                className="m-auto w-sm max-w-[90vw] rounded-2xl p-6 text-[#192f38] backdrop:bg-black/50"
                onCancel={(event) => {
                    if (form.processing) event.preventDefault();
                }}
            >
                <h2 id={title} className="text-xl font-semibold">
                    {label}?
                </h2>
                <p id={warning} className="my-4">
                    This will permanently retire its identifier. Creating another {kind} with the same name will give it
                    a new identifier.
                </p>
                {confirming && entry.hasEvidence && (
                    <div role="alert">
                        <EvidenceNotice archived={entry.archived} />
                    </div>
                )}
                {!entry.hasEvidence && form.errors.confirmed && <p role="alert">{form.errors.confirmed}</p>}
                <div className="flex flex-wrap justify-end gap-3">
                    <button
                        type="button"
                        className="min-h-11 px-3 font-semibold underline"
                        disabled={form.processing}
                        onClick={() => dialog.current?.close()}
                    >
                        Cancel
                    </button>
                    <button
                        type="button"
                        className="rounded-xl bg-red-800 px-4 py-3 font-semibold text-white disabled:opacity-60"
                        disabled={entry.hasEvidence || form.processing}
                        onClick={() =>
                            form.delete(url, {
                                preserveScroll: true,
                                onHttpException,
                                onSuccess: () => dialog.current?.close(),
                                onError: (errors) => {
                                    if (!errors.confirmed) dialog.current?.close();
                                },
                            })
                        }
                    >
                        Confirm deletion
                    </button>
                </div>
            </dialog>
        </>
    );
    return { deleting: confirming || form.processing || Boolean(error), deletion };
}
