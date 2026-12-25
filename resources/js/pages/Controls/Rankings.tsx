import { useState } from 'react';
import { Link, router } from '@inertiajs/react';
import type { Choice } from '../../types/evidence';

type Definition = Pick<Choice, 'id' | 'name'>;
type Cell = {
    score: string | null;
    rank: number | null;
    status: string | null;
    reasons: string[];
};
type RankingsProps = {
    control: Choice;
    variants: Definition[];
    variantId: string | null;
    conditions: Definition[];
    rows: { model: Definition; cells: Cell[] }[];
};

export default function Rankings({ control, variants, variantId, conditions, rows }: RankingsProps) {
    const path = `/controls/${control.id}`;
    return (
        <div className="min-h-screen bg-[#f6f5f0] text-[#192f38]">
            <main className="mx-auto max-w-screen-2xl px-5 py-9 wrap-anywhere">
                <Link className="font-semibold text-[#15695f] underline" href={path}>
                    Back to control
                </Link>
                <h1 className="mt-7 mb-3 font-serif text-4xl">Rankings</h1>
                <p className="font-semibold">
                    {control.name}
                    {control.archived && ' (Archived)'}
                </p>
                {variants.length === 0 ? (
                    <p className="mt-6">No active evaluation variant. Add or reactivate one to see rankings.</p>
                ) : (
                    <label className="mt-6 block">
                        Evaluation variant
                        <select
                            className="mt-1 block max-w-full rounded-lg border border-slate-400 bg-white p-2"
                            value={variantId ?? ''}
                            onChange={(event) => router.get(`${path}/rankings`, { variant: event.target.value })}
                        >
                            {!variantId && (
                                <option value="" disabled>
                                    Choose an active variant
                                </option>
                            )}
                            {variants.map(({ id, name }) => (
                                <option key={id} value={id}>
                                    {name}
                                </option>
                            ))}
                        </select>
                    </label>
                )}
                {!variantId && variants.length > 0 && (
                    <p role="alert" className="mt-3 text-red-800">
                        The selected evaluation variant is unavailable. Choose an active variant to see rankings.
                    </p>
                )}
                {variantId &&
                    (rows.length && conditions.length ? (
                        <Results rows={rows} conditions={conditions} />
                    ) : (
                        <p className="mt-6">Rankings require an active model and condition.</p>
                    ))}
            </main>
        </div>
    );
}

function Result({ score, rank, status, reasons }: Cell) {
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
        </>
    );
}

type Population = Pick<RankingsProps, 'rows' | 'conditions'>;

function Results({ rows, conditions }: Population) {
    const [view, setView] = useState('Matrix');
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
                        onClick={() => setView(name)}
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
                    tabIndex={0}
                    className="mt-6 max-h-[65vh] overflow-auto rounded-xl bg-white focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-teal-800"
                >
                    <table className="w-full text-left tabular-nums">
                        <caption className="p-4 text-left font-semibold">
                            Stationary acceptability and global rank
                        </caption>
                        <thead className="text-white">
                            <tr>
                                <th scope="col" className="sticky top-0 left-0 z-20 bg-[#193e44] p-4">
                                    Model
                                </th>
                                {conditions.map(({ id, name }) => (
                                    <th key={id} scope="col" className="sticky top-0 z-10 min-w-40 bg-[#193e44] p-4">
                                        {name}
                                    </th>
                                ))}
                            </tr>
                        </thead>
                        <tbody>
                            {rows.map(({ model, cells }) => (
                                <tr key={model.id} className="border-t border-slate-200">
                                    <th scope="row" className="sticky left-0 w-36 min-w-28 max-w-36 bg-slate-50 p-4">
                                        {model.name}
                                    </th>
                                    {cells.map((cell, index) => (
                                        <td key={conditions[index].id} className="p-4 align-top">
                                            <Result {...cell} />
                                        </td>
                                    ))}
                                </tr>
                            ))}
                        </tbody>
                    </table>
                </div>
            ) : (
                <RankingList rows={rows} conditions={conditions} />
            )}
        </>
    );
}

function RankingList({ rows, conditions }: Population) {
    const [sort, setSort] = useState('rank');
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
                    onChange={(event) => setSort(event.target.value)}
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
                            <strong className="block">{model.name}</strong>
                            {condition.name}
                        </div>
                        <div>
                            <Result {...cell} />
                        </div>
                    </li>
                ))}
            </ul>
        </>
    );
}
