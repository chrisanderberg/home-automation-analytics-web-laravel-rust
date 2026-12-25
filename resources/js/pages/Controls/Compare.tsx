import { router } from '@inertiajs/react';
import { useState } from 'react';
import { ControlNavigation } from '../../components/ControlNavigation';
import { EvidenceDownload } from '../../components/EvidenceDownload';
import type { Choice } from '../../types/evidence';

type Result = { score: string; rank: number; status: string | null };
type Row = {
    model: string;
    condition: string;
    baseline: Result;
    alternative: Result;
    movement: number;
    change: string;
};
type Pair = { baseline: string | null; alternative: string | null };
type Props = Pair & { control: Choice; variants: Choice[]; rows: Row[] };

export default function Compare(props: Props) {
    const { control, variants, rows } = props;
    const [pending, setPending] = useState<Pair | null>(null);
    const [failed, setFailed] = useState(false);
    const { baseline, alternative } = pending ?? props;
    const path = `/controls/${control.id}`;
    function visit(left: string | null, right: string | null) {
        const pair = { baseline: left, alternative: right };
        setPending(pair);
        setFailed(false);
        router.get(
            `${path}/compare`,
            { baseline: left ?? '', alternative: right ?? '' },
            {
                onNetworkError: () => {
                    setFailed(true);
                    return false;
                },
                onFinish: () => setPending((current) => (current === pair ? null : current)),
            },
        );
    }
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
                ) : rows.length ? (
                    <Results rows={rows} />
                ) : (
                    <p>No pairs are rankable in both variants.</p>
                )}
            </main>
        </div>
    );
}

const columns = {
    Model: (row: Row) => row.model,
    Condition: (row: Row) => row.condition,
    'Baseline score': (row: Row) => -row.baseline.rank,
    'Baseline rank': (row: Row) => row.baseline.rank,
    'Alternative score': (row: Row) => -row.alternative.rank,
    'Alternative rank': (row: Row) => row.alternative.rank,
    'Acceptability change': (row: Row) => Number(row.change),
    'Rank movement': (row: Row) => row.movement,
};
type Column = keyof typeof columns;

function Results({ rows }: { rows: Row[] }) {
    const [sort, setSort] = useState<{ column: Column; descending: boolean }>({ column: 'Model', descending: false });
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
            <div className="mt-5 overflow-x-auto rounded-xl bg-white">
                <table className="w-full text-left tabular-nums [&_td]:p-3 [&_th]:p-3">
                    <caption className="p-3 text-left font-semibold">Shared ranks and stationary acceptability</caption>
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
                                                setSort({ column, descending: selected && !sort.descending })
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
                        {sorted.map(({ model, condition, baseline, alternative, change, movement }) => (
                            <tr key={JSON.stringify([model, condition])} className="border-t border-slate-200">
                                <th scope="row">{model}</th>
                                <td>{condition}</td>
                                <td>
                                    {baseline.score}
                                    {baseline.status && <small className="block">{baseline.status}</small>}
                                </td>
                                <td>{baseline.rank}</td>
                                <td>
                                    {alternative.score}
                                    {alternative.status && <small className="block">{alternative.status}</small>}
                                </td>
                                <td>{alternative.rank}</td>
                                <td className="whitespace-nowrap">{change} pp</td>
                                <td className="font-semibold whitespace-nowrap">
                                    {movement > 0
                                        ? `Climb +${movement}`
                                        : movement < 0
                                          ? `Fall ${movement}`
                                          : 'Unchanged 0'}
                                </td>
                            </tr>
                        ))}
                    </tbody>
                </table>
            </div>
        </>
    );
}
