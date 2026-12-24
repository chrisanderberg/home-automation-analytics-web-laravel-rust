import { useForm } from '@inertiajs/react';
import { createContext, useContext, useId, useState } from 'react';
import type { Entry } from '../types/controls';

export const action =
    'inline-flex cursor-pointer rounded-xl bg-[#15695f] px-5 py-3 font-semibold text-white hover:bg-[#11564e] disabled:opacity-60';

export type MissingHandler = (response: { status: number }) => false | undefined;
export const MissingEntry = createContext<MissingHandler | undefined>(undefined);

export function useMissingEntry(onMissing?: () => void) {
    const [missing, setMissing] = useState(false);
    const onHttpException: MissingHandler = (response) => {
        if (response.status === 404) {
            setMissing(true);
            onMissing?.();
            return false;
        }
    };
    return { missing, onHttpException };
}

type FormProps = { kind: string; url: string; close: () => void; entry?: Entry; retired?: boolean };

type EditProps = FormProps & {
    entry: Entry;
    editing: boolean;
    edit: () => void;
};

export function EditMetadata({ kind, url, entry, editing, edit, close, retired }: EditProps) {
    return editing ? (
        <MetadataForm kind={kind} url={url} entry={entry} retired={retired} close={close} />
    ) : (
        <button
            type="button"
            className="cursor-pointer py-3 font-semibold text-[#15695f] underline"
            aria-label={`Edit ${kind} ${entry.name}`}
            onClick={edit}
        >
            Edit {kind}
        </button>
    );
}

export function MetadataForm({ kind, url, close, entry, retired }: FormProps) {
    const onHttpException = useContext(MissingEntry);
    const form = useForm({
        name: entry?.name ?? '',
        description: entry?.description ?? '',
        revision: entry?.revision ?? null,
    });
    const stale = entry && entry.revision !== form.data.revision;
    const nameHelp = useId();
    const nameError = !retired && form.errors.name ? `${nameHelp}-error` : undefined;
    const descriptionHelp = useId();
    const descriptionError = !retired && form.errors.description ? `${descriptionHelp}-error` : undefined;
    return (
        <form
            className="space-y-4 rounded-2xl bg-white p-6 shadow-sm"
            onSubmit={(event) => {
                event.preventDefault();
                if (retired || stale) return;
                if (entry) {
                    form.put(url, {
                        preserveScroll: true,
                        onSuccess: close,
                        onHttpException,
                    });
                } else {
                    form.post(url, { preserveScroll: kind !== 'control', onSuccess: close, onHttpException });
                }
            }}
        >
            <h2 className="text-xl font-semibold">
                {entry ? 'Edit' : 'New'} {kind}
            </h2>
            {retired && (
                <p role="alert" className="rounded-lg bg-amber-100 p-3 text-amber-950">
                    This {entry ? kind : 'control'} was deleted. Its original identifier is permanently retired. Copy
                    your draft before dismissing it. A replacement with the same name has a different identifier.
                </p>
            )}
            {!retired && entry?.hasEvidence && (
                <p className="rounded-lg bg-amber-100 p-3 text-amber-950">
                    Corrections only. Existing evidence stays with this {kind}. If the meaning changes, create a new
                    definition and coordinate the change with your external system.
                </p>
            )}
            <p>
                Use simple labels and descriptions. Leave out credentials, personal observations and sensitive household
                details.
            </p>
            <label className="block font-semibold">
                Name
                <input
                    name="name"
                    aria-required={retired ? undefined : true}
                    className="mt-2 block w-full rounded-lg border p-3 font-normal"
                    readOnly={retired}
                    value={form.data.name}
                    onChange={(event) => form.setData('name', event.target.value)}
                    aria-invalid={!!nameError}
                    aria-describedby={nameError ? `${nameHelp} ${nameError}` : nameHelp}
                />
            </label>
            <p id={nameHelp} className="text-sm">
                Up to 100 characters. Extra spaces are collapsed.
            </p>
            {nameError && (
                <p id={nameError} role="alert" className="text-red-800">
                    {form.errors.name}
                </p>
            )}
            <label className="block font-semibold">
                Description (optional)
                <textarea
                    name="description"
                    className="mt-2 block w-full rounded-lg border p-3 font-normal"
                    readOnly={retired}
                    value={form.data.description}
                    onChange={(event) => form.setData('description', event.target.value)}
                    aria-invalid={!!descriptionError}
                    aria-describedby={descriptionError ? `${descriptionHelp} ${descriptionError}` : descriptionHelp}
                />
            </label>
            <p id={descriptionHelp} className="text-sm">
                Up to 2,000 characters.
            </p>
            {descriptionError && (
                <p id={descriptionError} role="alert" className="text-red-800">
                    {form.errors.description}
                </p>
            )}
            {!retired && stale && !form.processing && (
                <div role="alert" className="space-y-2 rounded-xl bg-amber-100 p-4 text-amber-950">
                    <p>{form.errors.revision ?? 'Review the latest values before saving again.'}</p>
                    <strong>Latest name</strong>
                    <p>{entry.name}</p>
                    <strong>Latest description</strong>
                    <p className="whitespace-pre-wrap">{entry.description || 'No description'}</p>
                    <button
                        type="button"
                        className="cursor-pointer py-3 text-left font-semibold underline"
                        onClick={() => {
                            form.setData('revision', entry.revision);
                            form.clearErrors('revision');
                        }}
                    >
                        I reviewed the latest values
                    </button>
                </div>
            )}
            <div className="flex flex-wrap gap-4">
                {!retired && (
                    <button type="submit" className={action} disabled={form.processing || stale}>
                        Save {kind}
                    </button>
                )}
                <button
                    type="button"
                    className="cursor-pointer p-2 underline"
                    disabled={form.processing}
                    onClick={() => {
                        form.reset();
                        form.clearErrors();
                        close();
                    }}
                >
                    {retired ? 'Dismiss draft' : 'Cancel'}
                </button>
            </div>
        </form>
    );
}

export function Missing({ types }: { types: string[] }) {
    return types.map((kind) => (
        <p key={kind}>
            Missing {kind === 'evaluation variant' ? 'an' : 'a'} {kind}
        </p>
    ));
}

export function useArchiveFilter<T>(group: string, entries: T[], archived: (entry: T) => boolean) {
    const [show, setShow] = useState(false);
    const active = entries.filter((entry) => !archived(entry));
    const count = entries.length - active.length;
    return {
        showArchived: show,
        visible: show ? entries : active,
        activeCount: active.length,
        filter: count > 0 && (
            <label className="mt-3 flex min-h-11 cursor-pointer items-center gap-2">
                <input
                    type="checkbox"
                    className="size-5 accent-teal-800"
                    checked={show}
                    onChange={(event) => setShow(event.target.checked)}
                />
                Show archived {group} ({count})
            </label>
        ),
    };
}

export function ArchiveButton({
    url,
    kind,
    name,
    archived,
}: {
    url: string;
    kind: string;
    name?: string;
    archived: boolean;
}) {
    const onHttpException = useContext(MissingEntry);
    const form = useForm({});
    const verb = archived ? 'Reactivate' : 'Archive';
    return (
        <button
            type="button"
            className="block min-h-11 cursor-pointer font-semibold text-teal-800 underline disabled:opacity-60"
            disabled={form.processing}
            aria-label={name ? `${verb} ${kind} ${name}` : undefined}
            onClick={() =>
                form.submit(archived ? 'delete' : 'put', `${url}/archive`, { preserveScroll: true, onHttpException })
            }
        >
            {verb} {kind}
        </button>
    );
}
