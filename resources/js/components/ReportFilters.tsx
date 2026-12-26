import { Link } from '@inertiajs/react';
import type { useReportSelection } from './report';
import type { Choice } from '../types/evidence';
import type { ReportPopulation } from '../types/results';

export const action = 'cursor-pointer rounded px-2 py-1 font-semibold text-[#15695f] underline';

export function RefreshReport({
    generatedAt,
    selection,
}: {
    generatedAt: number;
    selection: ReturnType<typeof useReportSelection>;
}) {
    const generated = new Date(generatedAt);
    const models = selection.unavailable('models', selection.modelIds);
    const conditions = selection.unavailable('conditions', selection.conditionIds);
    return (
        <div className="mt-5 flex flex-wrap items-center gap-3">
            <button
                className="rounded-lg bg-[#15695f] px-4 py-2 font-semibold text-white disabled:opacity-60"
                disabled={!!selection.pending}
                onClick={() => selection.update({})}
            >
                Refresh report
            </button>
            <span>
                Generated <time dateTime={generated.toISOString()}>{generated.toLocaleString()}</time>
            </span>
            {(models > 0 || conditions > 0) && (
                <div role="alert" className="w-full rounded bg-amber-100 p-3">
                    {models > 0 && <p>Selected models unavailable: {models}.</p>}
                    {conditions > 0 && <p>Selected conditions unavailable: {conditions}.</p>}
                    These choices no longer exist in this control or are invalid. They were left out of the report.
                </div>
            )}
        </div>
    );
}

export function ReportFilters({
    modelOptions,
    conditionOptions,
    modelIds,
    conditionIds,
    update,
    path,
    variants,
}: ReportPopulation & {
    update: (changes: Record<string, string>) => void;
    path: string;
    variants: Choice[];
}) {
    return (
        <>
            <div className="grid gap-3 md:grid-cols-2">
                <PopulationChoices
                    kind="model"
                    options={modelOptions}
                    ids={modelIds}
                    change={(ids) => update({ models: ids.join(',') })}
                />
                <PopulationChoices
                    kind="condition"
                    options={conditionOptions}
                    ids={conditionIds}
                    change={(ids) => update({ conditions: ids.join(',') })}
                />
            </div>
            {(!modelOptions.length || !conditionOptions.length || !variants.length) && (
                <p className="mt-3">
                    Add missing definitions in{' '}
                    <Link className="underline" href={path}>
                        Experiment
                    </Link>
                    .
                </p>
            )}
        </>
    );
}

export function label(choice: Choice) {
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
