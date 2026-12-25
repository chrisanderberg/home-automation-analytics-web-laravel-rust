import { useId, useRef, useState } from 'react';

export type ResultCell = {
    score: string | null;
    precise: string | null;
    rank: number | null;
    status: string | null;
    reasons: string[];
    details: {
        acceptableMs: string;
        unacceptableMs: string;
        toAcceptable: string;
        toUnacceptable: string;
        failureRate: string | null;
        recoveryRate: string | null;
        observed: string | null;
    } | null;
};

function rate(value?: string | null) {
    return value ? `${value} per second` : 'Unavailable';
}

export function ScoreDetails({ cell, label, eligible }: { cell: ResultCell; label: string; eligible: number }) {
    const dialog = useRef<HTMLDialogElement>(null);
    const title = useId();
    const [open, setOpen] = useState(false);
    const { details, status, score, rank, reasons, precise } = cell;
    return (
        <>
            <button
                type="button"
                className="min-h-11 font-semibold text-[#15695f] underline"
                aria-label={`Inspect ${label}`}
                onClick={() => {
                    setOpen(true);
                    dialog.current?.showModal();
                }}
            >
                Inspect
            </button>
            <dialog
                ref={dialog}
                onClose={() => setOpen(false)}
                aria-labelledby={title}
                className="m-auto w-lg max-w-[92vw] rounded-2xl p-5 text-[#192f38] backdrop:bg-black/50"
            >
                <div className="flex items-center justify-between gap-3">
                    <h2 id={title} className="text-xl font-semibold">
                        {label}
                    </h2>
                    <button
                        type="button"
                        className="min-h-11 font-semibold underline"
                        onClick={() => dialog.current?.close()}
                    >
                        Close
                    </button>
                </div>
                {open && (
                    <>
                        <p className="my-2 font-semibold">{rank ? `Rank ${rank} of ${eligible}` : 'Unranked'}</p>
                        {status && (
                            <p className="rounded-lg bg-amber-50 p-3">
                                <strong>{status}. </strong>
                                {reasons.map((reason) => `${reason}. `)}
                                {!details && 'No holding time or transitions recorded.'}
                                {score &&
                                    (details?.toUnacceptable === '0'
                                        ? 'No failures recorded. The estimate depends on recoveries alone.'
                                        : 'No recoveries recorded. The estimate depends on failures alone.')}
                            </p>
                        )}
                        <dl className="my-4 divide-y divide-slate-200">
                            {[
                                ['Stationary acceptability', score ?? 'Unavailable'],
                                ['Observed acceptability', details?.observed ?? 'Unavailable'],
                                ['Acceptable duration', `${details?.acceptableMs ?? '0'} ms`],
                                ['Unacceptable duration', `${details?.unacceptableMs ?? '0'} ms`],
                                ['Transitions to unacceptable', details?.toUnacceptable ?? '0'],
                                ['Transitions to acceptable', details?.toAcceptable ?? '0'],
                                ['Failure rate', rate(details?.failureRate)],
                                ['Recovery rate', rate(details?.recoveryRate)],
                            ].map(([name, value]) => (
                                <div key={name} className="flex flex-wrap justify-between gap-x-3 py-2">
                                    <dt>{name}</dt>
                                    <dd className="min-w-0 font-semibold tabular-nums">{value}</dd>
                                </div>
                            ))}
                        </dl>
                        {precise && (
                            <p className="mb-3 text-sm">
                                Stationary acceptability with exact fraction
                                <br />
                                {precise}
                            </p>
                        )}
                        <p className="text-sm text-slate-600">
                            Observed acceptability is the share of total time spent acceptable. Failure and recovery
                            rates use time in the acceptable and unacceptable states respectively. A rate needs positive
                            time in its starting state. Stationary acceptability divides the recovery rate by the sum of
                            both rates.
                        </p>
                    </>
                )}
            </dialog>
        </>
    );
}
