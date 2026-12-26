import { RankBadge, RankLegend, rankScale } from '../../components/RankBadge';
import { RefreshReport, ReportFilters, action, label as choiceLabel } from '../../components/ReportFilters';
import { pendingVariant, usePresentation, useReportSelection } from '../../components/report';
import { useEffect, useState } from 'react';
import { ControlNavigation } from '../../components/ControlNavigation';
import { EvidenceDownload } from '../../components/EvidenceDownload';
import { ScoreDetails } from '../../components/ScoreDetails';
import type { Choice } from '../../types/evidence';
import type { RankScale, ResultCell, ReportContext, ReportPopulation } from '../../types/results';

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
                Pairs · <Arrow direction={up} count={climbs} label={`${climbs} ${climbs === 1 ? 'climb' : 'climbs'}`} />{' '}
                · <Arrow direction={down} count={falls} label={`${falls} ${falls === 1 ? 'fall' : 'falls'}`} /> ·{' '}
                <Arrow direction={level} count={unchanged} label={`${unchanged} unchanged`} />
            </p>
            <p>{leadersChanged ? 'Rank-one pairs changed.' : 'Rank-one pairs stayed the same.'}</p>
            <dl className="mt-3 grid gap-3 sm:grid-cols-2">
                <div>
                    <dt className="font-semibold">
                        Largest <Arrow direction={up} label="climb" />
                    </dt>
                    <dd>{largest(summary.largestClimb)}</dd>
                </div>
                <div>
                    <dt className="font-semibold">
                        Largest <Arrow direction={down} label="fall" />
                    </dt>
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
    const view = query.get('view') === 'table' ? 'Table' : 'Slope chart';
    const column = (Object.keys(columns) as Column[]).find((key) => key === query.get('sort')) ?? 'Model';
    const sort = { column, descending: query.get('direction') === 'desc' };
    const value = columns[sort.column];
    const scales = {
        baseline: rankScale(rows.map((row) => row.baseline.rank)),
        alternative: rankScale(rows.map((row) => row.alternative.rank)),
    };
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
                points (pp). Arrows show places gained, lost or unchanged.
            </p>
            <RankLegend />
            <p className="mt-1 text-sm">
                Each variant colors the same shared pairs independently. Tied pairs take the color at the midpoint of
                the places they share, so the same rank can have different colors.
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
                <SlopeChart scales={scales} rows={rows} labels={labels} />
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
                                        <td>
                                            <RankBadge scale={scales.baseline} rank={baseline.rank} />
                                        </td>
                                        <td>
                                            <Score
                                                pair={row}
                                                side="alternative"
                                                labels={labels}
                                                eligible={rows.length}
                                            />
                                        </td>
                                        <td>
                                            <RankBadge scale={scales.alternative} rank={alternative.rank} />
                                        </td>
                                        <td className="whitespace-nowrap">{change} pp</td>
                                        <td className="font-semibold whitespace-nowrap">
                                            <Movement value={movement} />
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

const up = { text: 'Climb', arrow: '↑' };
const down = { text: 'Fall', arrow: '↓' };
const level = { text: 'Unchanged', arrow: '→' };

function movementPresentation(movement: number) {
    return movement > 0 ? up : movement < 0 ? down : level;
}

function Arrow({
    direction,
    count,
    label,
}: {
    direction: ReturnType<typeof movementPresentation>;
    count?: number;
    label: string;
}) {
    return (
        <span role="img" aria-label={label} className="font-semibold whitespace-nowrap text-black">
            {direction.arrow}
            {count !== undefined && ` ${count}`}
        </span>
    );
}

function Movement({ value }: { value: number }) {
    const direction = movementPresentation(value);
    const count = Math.abs(value);
    const label = `${direction.text} ${count} ${count === 1 ? 'place' : 'places'}`;
    return <Arrow direction={direction} count={count} label={label} />;
}

function SlopeChart({
    rows,
    labels,
    scales,
}: {
    rows: Row[];
    labels: Labels;
    scales: { baseline: RankScale; alternative: RankScale };
}) {
    const [selected, setSelected] = useState<Row | null>(null);
    const [hovered, setHovered] = useState<Row | null>(null);
    const [focused, setFocused] = useState<Row | null>(null);
    const highlighted = selected ?? hovered ?? focused;

    function clearTrace() {
        setSelected(null);
        setHovered(null);
        setFocused(null);
    }
    useEffect(() => {
        if (!selected) return;
        function dismiss(event: KeyboardEvent) {
            if (event.key === 'Escape') clearTrace();
        }
        window.addEventListener('keydown', dismiss);
        return () => window.removeEventListener('keydown', dismiss);
    }, [selected]);

    function ranked(side: keyof Labels) {
        return [...rows].sort(
            (a, b) =>
                a[side].rank - b[side].rank ||
                a.model.name.localeCompare(b.model.name) ||
                a.condition.name.localeCompare(b.condition.name),
        );
    }
    const baseline = ranked('baseline');
    const alternative = ranked('alternative');
    // Equal-height grid rows put each endpoint at the midpoint of its own slot, including ties.
    const center = (index: number) => `${((index + 0.5) / rows.length) * 100}%`;
    const destinations = new Map(alternative.map((row, index) => [row, center(index)]));
    function endpoints(side: keyof Labels, ordered: Row[]) {
        const scale = scales[side];
        return (
            <div role="group" aria-label={labels[side]} className="grid auto-rows-fr">
                {ordered.map((row) => {
                    const { rank, score, status } = row[side];
                    return (
                        <button
                            key={row.model.id + row.condition.id}
                            aria-pressed={selected === row}
                            onPointerEnter={(event) => {
                                if (event.pointerType !== 'touch') setHovered(row);
                            }}
                            onPointerLeave={() => setHovered(null)}
                            onFocus={() => {
                                setHovered(null);
                                setFocused(row);
                            }}
                            onBlur={() => setFocused(null)}
                            onClick={() => (selected === row ? clearTrace() : setSelected(row))}
                            className={`my-1 rounded-lg border p-1 text-left sm:p-2 ${highlighted === row ? 'border-[#15695f] bg-[#e2ece8] ring-1' : 'border-slate-300'}`}
                        >
                            <strong className="block">{choiceLabel(row.model)}</strong>
                            <span className="block">{choiceLabel(row.condition)}</span>
                            <span className="flex flex-wrap items-center gap-1 sm:gap-2">
                                {score}
                                <RankBadge scale={scale} rank={rank}>
                                    {rank}
                                    {scale.counts.get(rank)! > 1 && ' tied'}
                                </RankBadge>
                                {side === 'alternative' && <Movement value={row.movement} />}
                            </span>
                            {status && <span className="block text-sm">{status}</span>}
                        </button>
                    );
                })}
            </div>
        );
    }
    return (
        <figure aria-label="Shared ranks" className="rounded-xl bg-white p-3 tabular-nums sm:p-6">
            <p className="mb-3 text-sm">
                Hover or focus to trace a pair. Select either end to pin it. Select it again or press Escape to clear.
            </p>
            <div className="-mx-1 overflow-x-auto px-1">
                <div className="min-w-72">
                    <div className="grid grid-cols-2 gap-3 font-semibold">
                        <span>{labels.baseline}</span>
                        <span className="text-right">{labels.alternative}</span>
                    </div>
                    <div className="grid grid-cols-[2fr_1fr_2fr] text-sm sm:text-base">
                        {endpoints('baseline', baseline)}
                        <div className="relative">
                            <svg aria-hidden="true" className="absolute inset-0 h-full w-full">
                                {baseline.map((row, index) => (
                                    <line
                                        key={row.model.id + row.condition.id}
                                        x1="0"
                                        x2="100%"
                                        y1={center(index)}
                                        y2={destinations.get(row)}
                                        stroke="black"
                                        strokeWidth={highlighted === row ? 5 : 3}
                                        opacity={highlighted && highlighted !== row ? 0.14 : 1}
                                    />
                                ))}
                            </svg>
                        </div>
                        {endpoints('alternative', alternative)}
                    </div>
                </div>
            </div>
        </figure>
    );
}
