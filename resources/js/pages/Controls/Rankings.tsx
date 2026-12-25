import { useState } from 'react';
import { Link, router, usePage } from '@inertiajs/react';
import { ControlNavigation } from '../../components/ControlNavigation';
import { EvidenceDownload } from '../../components/EvidenceDownload';
import { ScoreDetails } from '../../components/ScoreDetails';
import type { Choice } from '../../types/evidence';
import type { ResultCell } from '../../types/results';

type RankingsProps = {
    control: Choice;
    modelOptions: Choice[];
    conditionOptions: Choice[];
    modelIds: string[];
    variants: Choice[];
    variantId: string | null;
    conditions: Choice[];
    rows: { model: Choice; cells: ResultCell[] }[];
};

const action = 'cursor-pointer rounded px-2 py-1 font-semibold text-[#15695f] underline';

export default function Rankings({
    control,
    variants,
    variantId,
    conditions,
    rows,
    modelOptions,
    conditionOptions,
    modelIds,
}: RankingsProps) {
    const path = `/controls/${control.id}`;
    const report = `${path}/rankings`;
    const query = new URLSearchParams(usePage().url.split('?')[1]);
    const custom = query.has('models') || query.has('conditions');
    const eligible = rows.reduce((count, row) => count + row.cells.filter((cell) => cell.rank !== null).length, 0);
    const activeVariant = variants.some((v) => !v.archived);
    const unavailable = !variantId && query.has('variant');
    const [busy, setBusy] = useState(false);
    function update(key?: string, value?: string) {
        if (key) query.set(key, value || 'none');
        setBusy(true);
        router.get(
            key ? `${report}?${query}` : report,
            {},
            { preserveScroll: true, preserveState: true, onFinish: () => setBusy(false) },
        );
    }
    return (
        <div className="min-h-screen bg-[#f6f5f0] text-[#192f38]">
            <main className="mx-auto max-w-screen-2xl px-5 py-9 wrap-anywhere">
                <ControlNavigation controlId={control.id} current="Rankings" />
                <h1 className="mt-7 mb-3 font-serif text-4xl">Rankings</h1>
                <p className={control.archived ? 'rounded bg-amber-100 p-3 font-bold text-amber-950' : 'font-semibold'}>
                    {label(control)}
                </p>
                <EvidenceDownload controlId={control.id} />
                <fieldset disabled={busy} className="mt-5 min-w-0 space-y-3">
                    <div className="flex flex-wrap items-end justify-between gap-3">
                        {variants.length > 0 && (
                            <label className="min-w-0 font-semibold">
                                Evaluation variant
                                <select
                                    className="mt-1 block max-w-full rounded-lg border border-slate-400 bg-white p-2"
                                    value={variantId ?? ''}
                                    onChange={(event) => update('variant', event.target.value)}
                                >
                                    {!variantId && (
                                        <option value="" disabled>
                                            Choose a variant
                                        </option>
                                    )}
                                    {variants.map((v) => (
                                        <option key={v.id} value={v.id}>
                                            {label(v)}
                                        </option>
                                    ))}
                                </select>
                            </label>
                        )}
                        <button className={action} onClick={() => update()}>
                            Restore defaults
                        </button>
                    </div>
                    {!activeVariant && (
                        <p>
                            No active evaluation variant.{' '}
                            {variants.length
                                ? 'Choose an archived variant or reactivate one.'
                                : 'Add one to see rankings.'}
                        </p>
                    )}
                    {unavailable && (
                        <p role="alert">The selected evaluation variant is unavailable. Choose another variant.</p>
                    )}
                    <div className="grid gap-3 md:grid-cols-2">
                        <PopulationChoices
                            kind="model"
                            options={modelOptions}
                            ids={modelIds}
                            change={(ids) => update('models', ids.join(','))}
                        />
                        <PopulationChoices
                            kind="condition"
                            options={conditionOptions}
                            ids={conditions.map((c) => c.id)}
                            change={(ids) => update('conditions', ids.join(','))}
                        />
                    </div>
                </fieldset>
                {(!modelOptions.length || !conditionOptions.length || !variants.length) && (
                    <p className="mt-3">
                        Add missing definitions in{' '}
                        <Link className="underline" href={path}>
                            Experiment
                        </Link>
                        .
                    </p>
                )}
                <p role="status" className="mt-4 font-semibold">
                    {custom ? 'Custom population' : 'Default population'}
                    {variantId && ` · ${eligible} of ${modelIds.length * conditions.length} pairs eligible`}
                </p>
                {rows.length > 0 && (
                    <div className="mt-6 overflow-x-auto rounded-xl bg-white">
                        <table className="w-full text-left tabular-nums">
                            <caption className="p-4 text-left font-semibold">
                                Stationary acceptability and global rank
                            </caption>
                            <thead className="bg-[#193e44] text-white">
                                <tr>
                                    <th scope="col" className="p-4">
                                        Model
                                    </th>
                                    {conditions.map((condition) => (
                                        <th key={condition.id} scope="col" className="min-w-40 p-4">
                                            {label(condition)}
                                        </th>
                                    ))}
                                </tr>
                            </thead>
                            <tbody>
                                {rows.map(({ model, cells }) => (
                                    <tr key={model.id} className="border-t border-slate-200">
                                        <th scope="row" className="min-w-28 p-4">
                                            {label(model)}
                                        </th>
                                        {cells.map(({ score, rank, status, reasons }, index) => (
                                            <td key={conditions[index].id} className="p-4 align-top">
                                                {score && (
                                                    <strong className="block text-xl text-[#15695f]">{score}</strong>
                                                )}
                                                {rank && <span className="block">Rank {rank}</span>}
                                                {status && <span className="block font-medium">{status}</span>}
                                                {reasons.map((reason) => (
                                                    <small key={reason} className="block text-slate-600">
                                                        {reason}
                                                    </small>
                                                ))}
                                                <ScoreDetails
                                                    cell={cells[index]}
                                                    label={`${label(model)} / ${label(conditions[index])}`}
                                                    eligible={eligible}
                                                />
                                            </td>
                                        ))}
                                    </tr>
                                ))}
                            </tbody>
                        </table>
                    </div>
                )}
            </main>
        </div>
    );
}

function label(choice: Choice) {
    return choice.name + (choice.archived ? ' (Archived)' : '');
}

function PopulationChoices({
    kind,
    options,
    ids,
    change,
}: {
    kind: 'model' | 'condition';
    options: Choice[];
    ids: string[];
    change: (ids: string[]) => void;
}) {
    const selected = new Set(ids);
    const excluded = options.filter((option) => option.archived && !selected.has(option.id));
    return (
        <fieldset className="min-w-0 rounded-lg border border-slate-300 bg-white p-3">
            <legend className="font-semibold">{kind === 'model' ? 'Models' : 'Conditions'}</legend>
            {!options.length ? (
                <p>No {kind}s defined.</p>
            ) : (
                <>
                    <div className="mb-1 flex flex-wrap gap-2">
                        <button className={action} onClick={() => change(options.map((o) => o.id))}>
                            Select all
                        </button>
                        <button className={action} onClick={() => change([])}>
                            Clear
                        </button>
                    </div>
                    {!options.some((o) => !o.archived) && (
                        <p>
                            No active {kind}s. Select an archived {kind} to include it.
                        </p>
                    )}
                    <div className="flex flex-wrap gap-x-4">
                        {options.map((option) => (
                            <label key={option.id} className="flex items-center gap-2 py-2">
                                <input
                                    type="checkbox"
                                    checked={selected.has(option.id)}
                                    onChange={(event) =>
                                        change(
                                            event.target.checked
                                                ? [...ids, option.id]
                                                : ids.filter((id) => id !== option.id),
                                        )
                                    }
                                />
                                {label(option)}
                            </label>
                        ))}
                    </div>
                    {excluded.length > 0 && (
                        <p className="text-sm text-slate-600">
                            Archived {kind}s excluded: {excluded.map((o) => o.name).join(', ')}
                        </p>
                    )}
                    {!ids.length && <p className="font-semibold">Choose at least one {kind}.</p>}
                </>
            )}
        </fieldset>
    );
}
