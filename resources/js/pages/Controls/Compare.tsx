import { RefreshReport, ReportFilters, action, label as choiceLabel } from '../../components/ReportFilters';
import { pendingVariant, usePresentation, useReportSelection } from '../../components/report';
import { useState } from 'react';
import { ControlNavigation } from '../../components/ControlNavigation';
import { EvidenceDownload } from '../../components/EvidenceDownload';
import { ScoreDetails } from '../../components/ScoreDetails';
import type { Choice } from '../../types/evidence';
import type { ResultCell, ReportContext, ReportPopulation } from '../../types/results';

type ReportPair = {
    model: Choice;
    condition: Choice;
    baseline: ResultCell;
    alternative: ResultCell;
};
type Row = ReportPair & {
    baseline: ResultCell & { rank: number };
    alternative: ResultCell & { rank: number };
    movement: number;
    change: string;
};
type Pair = { baseline: string | null; alternative: string | null };
type Summary = {
    climbs: number;
    falls: number;
    unchanged: number;
    largestClimb: number | null;
    largestFall: number | null;
    leadersChanged: boolean;
};
type Props = Pair &
    ReportContext &
    ReportPopulation & {
        rows: Row[];
        exclusions: ReportPair[];
        summary: Summary | null;
    };

export default function Compare(props: Props) {
    const { control, variants, rows, exclusions } = props;
    const selection = useReportSelection(props);
    const { pending, failed, update, modelIds, conditionIds, custom } = selection;
    const baseline = pending
        ? pendingVariant(variants, pending.get('baseline'), pending.has('baseline') ? null : pending.get('alternative'))
        : props.baseline;
    const alternative = pending ? pendingVariant(variants, pending.get('alternative'), baseline) : props.alternative;
    const path = `/controls/${control.id}`;
    function visit(left: string | null, right: string | null) {
        update({ baseline: left ?? '', alternative: right ?? '' });
    }
    function variantName(id: string | null) {
        const variant = variants.find((v) => v.id === id);
        if (!variant) return '';
        return choiceLabel(variant);
    }
    const labels = {
        baseline: `Baseline · ${variantName(baseline)}`,
        alternative: `Alternative · ${variantName(alternative)}`,
    };
    function picker(label: string, value: string | null, other: string | null, choose: (id: string) => void) {
        return (
            <label className="min-w-0 font-semibold">
                {label}
                <select
                    className="mt-1 block w-full rounded-lg border border-slate-400 bg-white p-2 font-normal"
                    value={value ?? ''}
                    onChange={(event) => choose(event.target.value)}
                >
                    {!value && (
                        <option value="" disabled>
                            Choose a variant
                        </option>
                    )}
                    {variants.map(({ id, name, archived }) => (
                        <option key={id} value={id} disabled={id === other}>
                            {name}
                            {archived && ' (Archived)'}
                        </option>
                    ))}
                </select>
            </label>
        );
    }
    return (
        <div className="min-h-screen bg-[#f6f5f0] text-[#192f38]">
            <main className="mx-auto max-w-screen-2xl px-5 py-9 wrap-anywhere">
                <ControlNavigation controlId={control.id} current="Compare" />
                <h1 className="mt-7 mb-3 font-serif text-4xl">Compare</h1>
                <p className="font-semibold">
                    {control.name}
                    {control.archived && ' (Archived)'}
                </p>
                <EvidenceDownload controlId={control.id} />
                <RefreshReport generatedAt={props.generatedAt} selection={selection} />
                <div className="my-6 grid items-end gap-3 sm:grid-cols-[1fr_1fr_auto]">
                    {picker('Baseline', baseline, alternative, (id) => visit(id, alternative))}
                    {picker('Alternative', alternative, baseline, (id) => visit(baseline, id))}
                    <button
                        className="rounded-lg bg-[#15695f] px-5 py-2 font-semibold text-white disabled:opacity-50"
                        disabled={!baseline || !alternative}
                        onClick={() => visit(alternative, baseline)}
                    >
                        Swap
                    </button>
                </div>
                <div className="mb-5">
                    <div className="flex flex-wrap justify-between items-center">
                        <strong>{custom ? 'Custom population' : 'Default population'}</strong>
                        <button className={action} onClick={() => update()}>
                            Restore defaults
                        </button>
                    </div>
                    <ReportFilters
                        modelOptions={props.modelOptions}
                        conditionOptions={props.conditionOptions}
                        modelIds={modelIds}
                        conditionIds={conditionIds}
                        variants={variants}
                        path={path}
                        update={update}
                    />
                </div>
                {selection.unavailable('baseline', [baseline]) > 0 && (
                    <p role="alert">The selected baseline is unavailable. Choose another variant.</p>
                )}
                {selection.unavailable('alternative', [alternative]) > 0 && (
                    <p role="alert">The selected alternative is unavailable. Choose another variant.</p>
                )}
                {failed && <p role="alert">Could not load the comparison. Try again.</p>}
                {pending ? (
                    <p role="status">Loading comparison…</p>
                ) : !baseline || !alternative ? (
                    <p role="status">
                        Choose two different evaluation variants.{' '}
                        {variants.filter((v) => !v.archived).length < 2 && (
                            <>
                                Add or reactivate a variant on the control.
                                {variants.some((v) => v.archived) && ' You can also select an archived variant here.'}
                            </>
                        )}
                    </p>
                ) : (
                    <>
                        <p className="mb-3 font-semibold">
                            {rows.length + exclusions.length} selected · {rows.length} compared · {exclusions.length}{' '}
                            excluded
                        </p>
                        {props.summary && <MovementSummary summary={props.summary} rows={rows} />}
                        {rows.length ? (
                            <Results rows={rows} labels={labels} />
                        ) : (
                            <p>No pairs are rankable in both variants.</p>
                        )}
                        {exclusions.length > 0 && (
                            <details open={!rows.length} className="mt-5 rounded-xl bg-white p-4">
                                <summary className="cursor-pointer py-2 font-semibold">
                                    Excluded pairs ({exclusions.length})
                                </summary>
                                <ul aria-label="Excluded pairs" className="divide-y divide-slate-200">
                                    {exclusions.map((pair) => (
                                        <li
                                            key={pair.model.id + pair.condition.id}
                                            className="grid gap-3 py-4 sm:grid-cols-3"
                                        >
                                            <h2 className="font-semibold">
                                                {choiceLabel(pair.model)} · {choiceLabel(pair.condition)}
                                            </h2>
                                            {(['baseline', 'alternative'] as const).map((side) => (
                                                <div key={side}>
                                                    <h3 className="font-semibold">{labels[side]}</h3>
                                                    <Score
                                                        pair={pair}
                                                        side={side}
                                                        labels={labels}
                                                        eligible={rows.length}
                                                    />
                                                </div>
                                            ))}
                                        </li>
                                    ))}
                                </ul>
                            </details>
                        )}
                    </>
                )}
            </main>
        </div>
    );
}

function MovementSummary({ summary, rows }: { summary: Summary; rows: Row[] }) {
    const { climbs, falls, unchanged, leadersChanged } = summary;
    function largest(movement: number | null) {
        if (movement === null) return 'None';
        return (
            <>
                {Math.abs(movement)} {Math.abs(movement) === 1 ? 'place' : 'places'}
                <ul>
                    {rows
                        .filter((row) => row.movement === movement)
                        .map(({ model, condition }) => (
                            <li key={model.id + condition.id}>
                                {choiceLabel(model)} · {choiceLabel(condition)}
                            </li>
                        ))}
                </ul>
            </>
        );
    }
    return (
        <section aria-labelledby="movement-title" className="mb-5 rounded-xl bg-white p-5">
            <h2 id="movement-title" className="font-serif text-2xl">
                Rank movement
            </h2>
            <p>
                {climbs} {climbs === 1 ? 'climb' : 'climbs'} · {falls} {falls === 1 ? 'fall' : 'falls'} · {unchanged}{' '}
                unchanged
            </p>
            <p>{leadersChanged ? 'Rank-one pairs changed.' : 'Rank-one pairs stayed the same.'}</p>
            <dl className="mt-3 grid gap-3 sm:grid-cols-2">
                <div>
                    <dt className="font-semibold">Largest climb</dt>
                    <dd>{largest(summary.largestClimb)}</dd>
                </div>
                <div>
                    <dt className="font-semibold">Largest fall</dt>
                    <dd>{largest(summary.largestFall)}</dd>
                </div>
            </dl>
        </section>
    );
}

type Labels = { baseline: string; alternative: string };

function Score({
    pair,
    side,
    labels,
    eligible,
}: {
    pair: ReportPair;
    side: keyof Labels;
    labels: Labels;
    eligible: number;
}) {
    const cell = pair[side];
    return (
        <>
            {cell.score && <p>{cell.score}</p>}
            {cell.status && <p>{cell.status}</p>}
            {cell.reasons.map((reason) => (
                <p key={reason}>{reason}</p>
            ))}
            <ScoreDetails
                cell={cell}
                label={`${choiceLabel(pair.model)} · ${choiceLabel(pair.condition)} · ${labels[side]}`}
                eligible={eligible}
            />
        </>
    );
}

const columns = {
    Model: (row: Row) => row.model.name,
    Condition: (row: Row) => row.condition.name,
    'Baseline score': (row: Row) => -row.baseline.rank,
    'Baseline rank': (row: Row) => row.baseline.rank,
    'Alternative score': (row: Row) => -row.alternative.rank,
    'Alternative rank': (row: Row) => row.alternative.rank,
    'Acceptability change': (row: Row) => Number(row.change),
    'Rank movement': (row: Row) => row.movement,
};
type Column = keyof typeof columns;

function Results({ rows, labels }: { labels: Labels; rows: Row[] }) {
    const { query, present } = usePresentation();
    const view = query.get('view') === 'chart' ? 'Slope chart' : 'Table';
    const column = (Object.keys(columns) as Column[]).find((key) => key === query.get('sort')) ?? 'Model';
    const sort = { column, descending: query.get('direction') === 'desc' };
    const value = columns[sort.column];
    const sorted = [...rows].sort((a, b) => {
        const left = value(a),
            right = value(b);
        const order = typeof left === 'string' ? left.localeCompare(String(right)) : left - Number(right);
        return sort.descending ? -order : order;
    });
    return (
        <>
            <p>
                Ranks use only pairs rankable in both variants. Change is alternative minus baseline in percentage
                points (pp). A positive movement means a climb.
            </p>
            <div
                role="group"
                aria-label="Comparison view"
                className="my-5 inline-flex rounded-xl border border-slate-300 bg-white p-1"
            >
                {['Table', 'Slope chart'].map((option) => (
                    <button
                        key={option}
                        aria-pressed={view === option}
                        className="rounded-lg px-4 py-2 font-semibold aria-pressed:bg-[#15695f] aria-pressed:text-white"
                        onClick={() => present({ view: option === 'Table' ? 'table' : 'chart' })}
                    >
                        {option}
                    </button>
                ))}
            </div>
            {view === 'Slope chart' ? (
                <SlopeChart rows={sorted} labels={labels} />
            ) : (
                <div className="overflow-x-auto rounded-xl bg-white">
                    <table className="w-full text-left tabular-nums [&_td]:p-3 [&_th]:p-3">
                        <caption className="p-3 text-left font-semibold">
                            Shared ranks and stationary acceptability
                        </caption>
                        <thead className="bg-[#e2ece8]">
                            <tr>
                                {(Object.keys(columns) as Column[]).map((column) => {
                                    const selected = sort.column === column;
                                    return (
                                        <th
                                            key={column}
                                            scope="col"
                                            aria-sort={
                                                selected ? (sort.descending ? 'descending' : 'ascending') : undefined
                                            }
                                        >
                                            <button
                                                className="text-left underline"
                                                onClick={() =>
                                                    present({
                                                        sort: column,
                                                        direction: selected && !sort.descending ? 'desc' : 'asc',
                                                    })
                                                }
                                            >
                                                {column}
                                                <span aria-hidden="true">
                                                    {selected ? (sort.descending ? ' ↓' : ' ↑') : ''}
                                                </span>
                                            </button>
                                        </th>
                                    );
                                })}
                            </tr>
                        </thead>
                        <tbody>
                            {sorted.map((row) => {
                                const { model, condition, baseline, alternative, change, movement } = row;
                                return (
                                    <tr key={model.id + condition.id} className="border-t border-slate-200">
                                        <th scope="row">{choiceLabel(model)}</th>
                                        <td>{choiceLabel(condition)}</td>
                                        <td>
                                            <Score pair={row} side="baseline" labels={labels} eligible={rows.length} />
                                        </td>
                                        <td>{baseline.rank}</td>
                                        <td>
                                            <Score
                                                pair={row}
                                                side="alternative"
                                                labels={labels}
                                                eligible={rows.length}
                                            />
                                        </td>
                                        <td>{alternative.rank}</td>
                                        <td className="whitespace-nowrap">{change} pp</td>
                                        <td className="font-semibold whitespace-nowrap">
                                            {movementPresentation(movement).label}
                                        </td>
                                    </tr>
                                );
                            })}
                        </tbody>
                    </table>
                </div>
            )}
        </>
    );
}

function movementPresentation(movement: number) {
    if (movement > 0) {
        return { direction: 'Climb', label: `Climb +${movement}`, stroke: '#15695f', strokeDasharray: undefined };
    }
    if (movement < 0) {
        return { direction: 'Fall', label: `Fall ${movement}`, stroke: '#a44121', strokeDasharray: '8 5' };
    }
    return { direction: 'Unchanged', label: 'Unchanged 0', stroke: '#475569', strokeDasharray: undefined };
}

function SlopeChart({ rows, labels }: { rows: Row[]; labels: Labels }) {
    const [selected, setSelected] = useState<Row | null>(null);
    const counts = { baseline: new Map<number, number>(), alternative: new Map<number, number>() };
    for (const row of rows) {
        for (const side of ['baseline', 'alternative'] as const) {
            const rank = row[side].rank;
            counts[side].set(rank, (counts[side].get(rank) ?? 0) + 1);
        }
    }
    function label(side: keyof typeof counts, rank: number) {
        return counts[side].get(rank) === 1 ? String(rank) : `${rank} tied`;
    }
    const last = Math.max(...counts.baseline.keys(), ...counts.alternative.keys());
    const height = Math.max(144, (last - 1) * 36);
    const y = (rank: number) => (last === 1 ? height / 2 : ((rank - 1) * height) / (last - 1));
    return (
        <figure
            aria-label="Shared ranks"
            className="grid gap-6 rounded-xl bg-white p-4 tabular-nums lg:grid-cols-[3fr_2fr] lg:p-6"
        >
            <div>
                <div className="grid grid-cols-2 gap-3 font-semibold">
                    <span>{labels.baseline}</span>
                    <span className="text-right">{labels.alternative}</span>
                </div>
                <div className="relative mx-16 my-6 text-sm" style={{ height }} aria-hidden="true">
                    {(['baseline', 'alternative'] as const).map((side) =>
                        Array.from(counts[side].keys(), (rank) => (
                            <span
                                key={side + rank}
                                style={{ top: y(rank) }}
                                className={`absolute -translate-y-1/2 font-semibold whitespace-nowrap ${side === 'baseline' ? 'right-full pr-3' : 'left-full pl-3'}`}
                            >
                                {label(side, rank)}
                            </span>
                        )),
                    )}
                    <svg className="h-full w-full overflow-visible">
                        {rows.map((row, index) => {
                            const { stroke, strokeDasharray } = movementPresentation(row.movement);
                            return (
                                <line
                                    key={index}
                                    x1="0"
                                    x2="100%"
                                    y1={y(row.baseline.rank)}
                                    y2={y(row.alternative.rank)}
                                    stroke={stroke}
                                    strokeDasharray={strokeDasharray}
                                    strokeWidth={selected === row ? 5 : 3}
                                    strokeLinecap="round"
                                    opacity={selected && selected !== row ? 0.14 : 1}
                                />
                            );
                        })}
                        {(['baseline', 'alternative'] as const).map((side) =>
                            Array.from(counts[side].keys(), (rank) => (
                                <circle
                                    key={side + rank}
                                    cx={side === 'baseline' ? 0 : '100%'}
                                    cy={y(rank)}
                                    r={5}
                                    fill="#192f38"
                                />
                            )),
                        )}
                    </svg>
                </div>
            </div>
            <div>
                <p className="mb-3 text-sm">Select a pair to trace its line. Pairs tied at both ends share a line.</p>
                <div className="grid gap-2">
                    {rows.map((row) => (
                        <button
                            key={row.model.id + row.condition.id}
                            aria-pressed={selected === row}
                            onClick={() => setSelected(selected === row ? null : row)}
                            className="flex items-center justify-between gap-2 rounded-lg border border-slate-300 px-3 py-2 text-left aria-pressed:border-[#15695f] aria-pressed:bg-[#e2ece8] aria-pressed:ring-1"
                        >
                            <span>
                                <strong className="block">{choiceLabel(row.model)}</strong>
                                {choiceLabel(row.condition)}
                            </span>
                            <span className="text-right text-sm whitespace-nowrap">
                                <strong className="block">
                                    {label('baseline', row.baseline.rank)} →{' '}
                                    {label('alternative', row.alternative.rank)}
                                </strong>
                                {movementPresentation(row.movement).direction}
                            </span>
                        </button>
                    ))}
                </div>
            </div>
        </figure>
    );
}
