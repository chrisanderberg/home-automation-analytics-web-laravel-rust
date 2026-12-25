import { Link, router } from '@inertiajs/react';
import { ScoreDetails } from '../../components/ScoreDetails';
import type { Choice } from '../../types/evidence';
import type { ResultCell } from '../../types/results';

type Definition = Pick<Choice, 'id' | 'name'>;
type RankingsProps = {
    control: Choice;
    variants: Definition[];
    variantId: string | null;
    conditions: Definition[];
    rows: { model: Definition; cells: ResultCell[] }[];
};

export default function Rankings({ control, variants, variantId, conditions, rows }: RankingsProps) {
    const path = `/controls/${control.id}`;
    const eligible = rows.reduce((count, row) => count + row.cells.filter((cell) => cell.rank !== null).length, 0);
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
                                        {conditions.map(({ id, name }) => (
                                            <th key={id} scope="col" className="min-w-40 p-4">
                                                {name}
                                            </th>
                                        ))}
                                    </tr>
                                </thead>
                                <tbody>
                                    {rows.map(({ model, cells }) => (
                                        <tr key={model.id} className="border-t border-slate-200">
                                            <th scope="row" className="min-w-28 p-4">
                                                {model.name}
                                            </th>
                                            {cells.map(({ score, rank, status, reasons }, index) => (
                                                <td key={conditions[index].id} className="p-4 align-top">
                                                    {score && (
                                                        <strong className="block text-xl text-[#15695f]">
                                                            {score}
                                                        </strong>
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
                                                        label={`${model.name} / ${conditions[index].name}`}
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
                        <p className="mt-6">Rankings require an active model and condition.</p>
                    ))}
            </main>
        </div>
    );
}
