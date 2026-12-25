import { Link, usePage } from '@inertiajs/react';
import { useState } from 'react';

import { EvidenceDownload } from '../../components/EvidenceDownload';
import { RefreshEvidence, useEvidenceFilters } from '../../components/EvidenceFilters';
import { ResetEvidence } from '../../components/ResetEvidence';
import type { Choice, Choices, EvidenceRow } from '../../types/evidence';

function Duration({ ms }: { ms: string }) {
    let remaining = BigInt(ms);
    const parts = [];
    for (const [unit, size] of [
        ['d', 86400000n],
        ['h', 3600000n],
        ['m', 60000n],
        ['s', 1000n],
        ['ms', 1n],
    ] as const) {
        const count = remaining / size;
        if (count) parts.push(`${count}${unit}`);
        remaining %= size;
    }
    return (
        <>
            <span>{parts.join(' ') || '0s'}</span>
            <small className="block text-slate-600">{ms} ms</small>
        </>
    );
}

function Identity({ name, archived }: { name: string; archived: boolean }) {
    return (
        <>
            <span className="font-semibold">{name}</span>
            <span className={archived ? 'block text-sm text-amber-900' : 'block text-sm text-[#15695f]'}>
                {archived ? 'Archived' : 'Active'}
            </span>
        </>
    );
}

const columns = [
    'Model',
    'Condition',
    'Evaluation variant',
    'Acceptable duration',
    'Unacceptable duration',
    'Transitions to acceptable',
    'Transitions to unacceptable',
    'Action',
];

export default function Evidence({
    control,
    rows,
    refreshedAt,
    ...choices
}: Choices & {
    control: Choice;
    rows: EvidenceRow[];
    refreshedAt: number;
}) {
    const [busy, setBusy] = useState(false);
    const { errors } = usePage().props;
    const { filters, matches } = useEvidenceFilters(rows, choices);
    return (
        <div className="min-h-screen bg-[#f6f5f0] text-[#192f38]">
            <main className="mx-auto max-w-screen-2xl px-5 py-9 wrap-anywhere">
                <Link className="font-semibold text-[#15695f] underline" href={`/controls/${control.id}`}>
                    Back to control
                </Link>
                <h1 className="mt-7 mb-3 font-serif text-4xl">Evidence</h1>
                <Identity {...control} />
                <EvidenceDownload controlId={control.id} />
                {errors.confirmed && (
                    <p role="alert" className="mt-4 text-red-800">
                        {errors.confirmed}
                    </p>
                )}
                <RefreshEvidence busy={busy} setBusy={setBusy} refreshedAt={refreshedAt} />
                {filters}
                {matches.length === 0 ? (
                    <p className="mt-6 rounded-xl bg-white p-5">
                        {rows.length ? 'No evidence matches these filters.' : 'No evidence yet.'}
                    </p>
                ) : (
                    <table className="mt-6 block w-full table-fixed text-left text-sm tabular-nums lg:table">
                        <thead className="max-lg:sr-only">
                            <tr>
                                {columns.map((label) => (
                                    <th key={label} scope="col" className="p-3 align-bottom">
                                        {label}
                                    </th>
                                ))}
                            </tr>
                        </thead>
                        <tbody className="block lg:table-row-group">
                            {matches.map((row) => (
                                <tr
                                    key={JSON.stringify([row.modelId, row.conditionId, row.variantId])}
                                    className="mb-4 block border-b border-stone-200 bg-white max-lg:rounded-xl lg:table-row"
                                >
                                    {[
                                        <Identity key="model" name={row.model} archived={row.modelArchived} />,
                                        <Identity
                                            key="condition"
                                            name={row.condition}
                                            archived={row.conditionArchived}
                                        />,
                                        <Identity key="variant" name={row.variant} archived={row.variantArchived} />,
                                        <Duration key="acceptable" ms={row.acceptableMs} />,
                                        <Duration key="unacceptable" ms={row.unacceptableMs} />,
                                        row.toAcceptable,
                                        row.toUnacceptable,
                                        <ResetEvidence
                                            key={row.freshness}
                                            busy={busy}
                                            setBusy={setBusy}
                                            control={control}
                                            row={row}
                                        />,
                                    ].map((value, i) => (
                                        <td key={columns[i]} className="block p-3 align-top lg:table-cell">
                                            <span
                                                aria-hidden="true"
                                                className="block text-xs font-semibold text-slate-600 lg:hidden"
                                            >
                                                {columns[i]}
                                            </span>
                                            <div>{value}</div>
                                        </td>
                                    ))}
                                </tr>
                            ))}
                        </tbody>
                    </table>
                )}
            </main>
        </div>
    );
}
