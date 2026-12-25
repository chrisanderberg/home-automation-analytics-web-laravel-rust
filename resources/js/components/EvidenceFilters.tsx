import { router } from '@inertiajs/react';
import { useState } from 'react';

type Choice = { id: string; name: string; archived: boolean };
export type Choices = { models: Choice[]; conditions: Choice[]; variants: Choice[] };
export type Combination = { modelId: string; conditionId: string; variantId: string };

const all = { modelId: '', conditionId: '', variantId: '' };

export function useEvidenceFilters<T extends Combination>(rows: T[], choices: Choices) {
    const [selected, select] = useState(all);
    const matches = rows.filter(
        (row) =>
            (!selected.modelId || row.modelId === selected.modelId) &&
            (!selected.conditionId || row.conditionId === selected.conditionId) &&
            (!selected.variantId || row.variantId === selected.variantId),
    );
    const fields = [
        ['modelId', 'Model', choices.models],
        ['conditionId', 'Condition', choices.conditions],
        ['variantId', 'Evaluation variant', choices.variants],
    ] as const;
    const filters = (
        <div className="mt-6 grid gap-4 sm:grid-cols-2 lg:grid-cols-4">
            {fields.map(([key, label, options]) => (
                <label key={key} className="min-w-0 font-semibold">
                    {label}
                    <select
                        className="mt-1 block w-full rounded-lg border bg-white p-2 font-normal"
                        value={selected[key]}
                        onChange={(event) => select({ ...selected, [key]: event.target.value })}
                    >
                        <option value="">Any</option>
                        {selected[key] && !options.some((option) => option.id === selected[key]) && (
                            <option value={selected[key]}>
                                Deleted {label.toLowerCase()} ({selected[key]})
                            </option>
                        )}
                        {options.map((option) => (
                            <option key={option.id} value={option.id}>
                                {option.name}
                                {option.archived ? ' (Archived)' : ''}
                            </option>
                        ))}
                    </select>
                </label>
            ))}
            <button
                type="button"
                className="self-end p-2 font-semibold text-[#15695f] underline"
                onClick={() => select(all)}
            >
                Clear filters
            </button>
        </div>
    );
    return { matches, filters };
}

export function RefreshEvidence() {
    const [updated, setUpdated] = useState(() => new Date());
    const [busy, setBusy] = useState(false);
    const [failed, setFailed] = useState(false);
    function failure() {
        setFailed(true);
        return false;
    }
    function refresh() {
        setBusy(true);
        setFailed(false);
        router.reload({
            onSuccess: () => setUpdated(new Date()),
            onHttpException: failure,
            onNetworkError: failure,
            onError: failure,
            onFinish: () => setBusy(false),
        });
    }
    return (
        <div className="mt-5 flex flex-wrap items-center gap-3">
            <button
                type="button"
                className="rounded-lg bg-[#15695f] px-4 py-2 font-semibold text-white disabled:opacity-60"
                disabled={busy}
                onClick={refresh}
            >
                Refresh evidence
            </button>
            <span aria-live="polite">
                Last refreshed <time dateTime={updated.toISOString()}>{updated.toLocaleString()}</time>
            </span>
            {failed && <p role="alert">Refresh failed. Try again.</p>}
        </div>
    );
}
