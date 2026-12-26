import { compareHref, pendingVariant, usePresentation, useReportSelection } from '../../components/report';
import { RefreshReport, ReportFilters, action, label } from '../../components/ReportFilters';
import { ControlNavigation } from '../../components/ControlNavigation';
import { EvidenceDownload } from '../../components/EvidenceDownload';
import { ScoreDetails } from '../../components/ScoreDetails';
import type { Choice } from '../../types/evidence';
import type { ResultCell, ReportContext, ReportPopulation } from '../../types/results';

type RankingsProps = ReportContext &
    Omit<ReportPopulation, 'conditionIds'> & {
        variantId: string | null;
        conditions: Choice[];
        rows: { model: Choice; cells: ResultCell[] }[];
    };

export default function Rankings({
    control,
    generatedAt,
    variants,
    variantId,
    conditions,
    rows,
    modelOptions,
    conditionOptions,
    modelIds,
}: RankingsProps) {
    const path = `/controls/${control.id}`;
    const selection = useReportSelection({
        modelOptions,
        conditionOptions,
        modelIds,
        conditionIds: conditions.map((c) => c.id),
    });
    const { query, custom, update } = selection;
    const selectedVariant = selection.pending ? pendingVariant(variants, query.get('variant')) : variantId;
    const eligible = rows.reduce((count, row) => count + row.cells.filter((cell) => cell.rank !== null).length, 0);
    const activeVariant = variants.some((v) => !v.archived);
    const unavailable = selection.unavailable('variant', [selectedVariant]) > 0;
    return (
        <div className="min-h-screen bg-[#f6f5f0] text-[#192f38]">
            <main className="mx-auto max-w-screen-2xl px-5 py-9 wrap-anywhere">
                <ControlNavigation
                    controlId={control.id}
                    current="Rankings"
                    compareHref={compareHref(path, selectedVariant, selection)}
                />
                <h1 className="mt-7 mb-3 font-serif text-4xl">Rankings</h1>
                <p className={control.archived ? 'rounded bg-amber-100 p-3 font-bold text-amber-950' : 'font-semibold'}>
                    {label(control)}
                </p>
                <EvidenceDownload controlId={control.id} />
                <RefreshReport generatedAt={generatedAt} selection={selection} />
                <fieldset className="mt-5 min-w-0 space-y-3">
                    <div className="flex flex-wrap items-end justify-between gap-3">
                        {variants.length > 0 && (
                            <label className="min-w-0 font-semibold">
                                Evaluation variant
                                <select
                                    className="mt-1 block max-w-full rounded-lg border border-slate-400 bg-white p-2"
                                    value={selectedVariant ?? ''}
                                    onChange={(event) => update({ variant: event.target.value })}
                                >
                                    {!selectedVariant && (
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
                    <ReportFilters
                        modelOptions={modelOptions}
                        conditionOptions={conditionOptions}
                        modelIds={selection.modelIds}
                        conditionIds={selection.conditionIds}
                        variants={variants}
                        path={path}
                        update={update}
                    />
                </fieldset>
                {selection.failed && <p role="alert">Could not load the rankings. Try again.</p>}
                {!selection.pending && (
                    <>
                        <p role="status" className="mt-4 font-semibold">
                            {custom ? 'Custom population' : 'Default population'}
                            {variantId && ` · ${eligible} of ${modelIds.length * conditions.length} pairs eligible`}
                        </p>
                        {rows.length > 0 && <Results rows={rows} conditions={conditions} eligible={eligible} />}
                    </>
                )}
            </main>
        </div>
    );
}

function Result({
    cell,
    model,
    condition,
    eligible,
}: {
    cell: ResultCell;
    model: Choice;
    condition: Choice;
    eligible: number;
}) {
    const { score, rank, status, reasons } = cell;
    return (
        <>
            {score && <strong className="block text-xl text-[#15695f]">{score}</strong>}
            {rank && (
                <span
                    className={
                        rank === 1 ? 'inline-block rounded bg-teal-100 px-2 font-semibold text-teal-900' : 'block'
                    }
                >
                    Rank {rank}
                    {rank === 1 && ' · Top rank'}
                </span>
            )}
            {status && <span className="block font-medium">{status}</span>}
            {reasons.map((reason) => (
                <small key={reason} className="block text-slate-600">
                    {reason}
                </small>
            ))}
            <ScoreDetails cell={cell} label={`${label(model)} / ${label(condition)}`} eligible={eligible} />
        </>
    );
}

type Population = Pick<RankingsProps, 'rows' | 'conditions'> & { eligible: number };

function Results({ rows, conditions, eligible }: Population) {
    const { query, present } = usePresentation();
    const view = query.get('view') === 'list' ? 'List' : 'Matrix';
    return (
        <>
            <div
                role="group"
                aria-label="Rankings view"
                className="mt-6 inline-flex rounded-lg border border-teal-800 bg-white"
            >
                {['Matrix', 'List'].map((name) => (
                    <button
                        type="button"
                        key={name}
                        aria-pressed={view === name}
                        onClick={() => present({ view: name.toLowerCase() })}
                        className="min-h-11 rounded-md px-5 font-semibold text-teal-900 aria-pressed:bg-teal-800 aria-pressed:text-white focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-teal-800"
                    >
                        {name}
                    </button>
                ))}
            </div>
            {view === 'Matrix' ? (
                <div
                    role="region"
                    aria-label="Rankings matrix"
                    onFocus={({ currentTarget, target }) => {
                        if (!target.matches('td > button:focus-visible')) return;
                        const corner = currentTarget.querySelector('thead th')!.getBoundingClientRect();
                        currentTarget.style.scrollPadding = `${corner.height + 4}px 4px 4px ${corner.width + 4}px`;
                        target.scrollIntoView({ block: 'nearest', inline: 'nearest' });
                    }}
                    tabIndex={0}
                    className="mt-6 max-h-(--matrix-height) [--matrix-height:clamp(65vh,20rem,95vh)] overflow-auto rounded-xl bg-white focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-teal-800"
                >
                    <table className="w-full text-left tabular-nums">
                        <caption className="p-4 text-left font-semibold">
                            Stationary acceptability and global rank
                        </caption>
                        <thead className="text-white">
                            <tr>
                                <th scope="col" className="sticky top-0 left-0 z-20 bg-[#193e44] p-3">
                                    Model
                                </th>
                                {conditions.map((condition) => (
                                    <th
                                        key={condition.id}
                                        scope="col"
                                        className="sticky top-0 z-10 min-w-40 bg-[#193e44] px-2 leading-tight [@media(max-height:24rem)]:text-sm/4"
                                    >
                                        <span className="block max-h-[calc(var(--matrix-height)-4rem)] w-max max-w-[clamp(13.75rem,50vw,28rem)] overflow-auto py-1">
                                            {label(condition)}
                                        </span>
                                    </th>
                                ))}
                            </tr>
                        </thead>
                        <tbody>
                            {rows.map(({ model, cells }) => (
                                <tr key={model.id} className="border-t border-slate-200">
                                    <th
                                        scope="row"
                                        className="sticky left-0 w-24 min-w-24 max-w-24 bg-slate-50 p-3 sm:w-36 sm:max-w-36"
                                    >
                                        {label(model)}
                                    </th>
                                    {cells.map((cell, index) => (
                                        <td key={conditions[index].id} className="p-4 align-top">
                                            <Result
                                                cell={cell}
                                                model={model}
                                                condition={conditions[index]}
                                                eligible={eligible}
                                            />
                                        </td>
                                    ))}
                                </tr>
                            ))}
                        </tbody>
                    </table>
                </div>
            ) : (
                <RankingList rows={rows} conditions={conditions} eligible={eligible} />
            )}
        </>
    );
}

function RankingList({ rows, conditions, eligible }: Population) {
    const { query, present } = usePresentation();
    const sort = query.get('sort') ?? 'rank';
    const pairs = rows.flatMap(({ model, cells }) =>
        cells.map((cell, index) => ({ model, condition: conditions[index], cell })),
    );
    pairs.sort((a, b) => {
        if (sort === 'model') return a.model.name.localeCompare(b.model.name);
        if (sort === 'condition') return a.condition.name.localeCompare(b.condition.name);
        return (a.cell.rank ?? Number.MAX_SAFE_INTEGER) - (b.cell.rank ?? Number.MAX_SAFE_INTEGER);
    });
    return (
        <>
            <label className="mt-4 flex items-center gap-3">
                Sort by
                <select
                    className="min-h-11 rounded-lg border border-slate-400 bg-white p-2"
                    value={sort}
                    onChange={(event) => present({ sort: event.target.value })}
                >
                    <option value="rank">Global rank</option>
                    <option value="model">Model</option>
                    <option value="condition">Condition</option>
                </select>
            </label>
            <p className="my-4 font-semibold">Stationary acceptability and global rank</p>
            <ul aria-label="Rankings" className="divide-y divide-slate-200 rounded-xl bg-white tabular-nums">
                {pairs.map(({ model, condition, cell }) => (
                    <li key={model.id + '-' + condition.id} className="grid grid-cols-2 gap-3 p-4">
                        <div>
                            <strong className="block">{label(model)}</strong>
                            {label(condition)}
                        </div>
                        <div>
                            <Result cell={cell} model={model} condition={condition} eligible={eligible} />
                        </div>
                    </li>
                ))}
            </ul>
        </>
    );
}
