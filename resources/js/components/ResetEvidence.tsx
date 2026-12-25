import { useForm } from '@inertiajs/react';
import { useEffect, useId, useRef, useState } from 'react';

import type { Choice, EvidenceActions, EvidenceRow } from '../types/evidence';

export function ResetEvidence({
    control,
    row,
    busy,
    setBusy,
}: EvidenceActions & { control: Choice; row: EvidenceRow }) {
    const dialog = useRef<HTMLDialogElement>(null);
    const title = useId();
    const [reviewing, setReviewing] = useState(false);
    const [outcomeUnknown, setOutcomeUnknown] = useState(false);
    const { model, modelArchived, condition, conditionArchived, variant, variantArchived, ...review } = row;
    const form = useForm({ ...review, confirmed: true });
    useEffect(() => {
        if (reviewing) dialog.current?.showModal();
    }, [reviewing]);
    return (
        <>
            <button
                type="button"
                className="min-h-11 font-semibold text-red-800 underline disabled:opacity-60"
                disabled={busy}
                aria-label={`Reset ${model} / ${condition} / ${variant}`}
                onClick={() => setReviewing(true)}
            >
                Reset
            </button>
            <dialog
                ref={dialog}
                onClose={() => {
                    setReviewing(false);
                    setOutcomeUnknown(false);
                }}
                aria-labelledby={title}
                className="m-auto w-md max-w-[90vw] rounded-2xl p-6 text-[#192f38] backdrop:bg-black/50"
                onCancel={(event) => {
                    if (form.processing) event.preventDefault();
                }}
            >
                {reviewing && (
                    <>
                        <h2 id={title} className="text-xl font-semibold">
                            Reset evidence?
                        </h2>
                        <dl className="my-4 space-y-2">
                            {[
                                ['Control', control.name, control.archived],
                                ['Model', model, modelArchived],
                                ['Condition', condition, conditionArchived],
                                ['Evaluation variant', variant, variantArchived],
                            ].map(([label, name, archived]) => (
                                <div key={String(label)}>
                                    <dt className="text-slate-600">{label}</dt>
                                    <dd>
                                        <strong>{name}</strong> · <span>{archived ? 'Archived' : 'Active'}</span>
                                    </dd>
                                </div>
                            ))}
                            <dt>Acceptable duration</dt>
                            <dd>{review.acceptableMs} ms</dd>
                            <dt>Unacceptable duration</dt>
                            <dd>{review.unacceptableMs} ms</dd>
                            <dt>Transitions to acceptable</dt>
                            <dd>{review.toAcceptable}</dd>
                            <dt>Transitions to unacceptable</dt>
                            <dd>{review.toUnacceptable}</dd>
                        </dl>
                        <p>
                            This permanently clears these four totals. A delayed contribution first accepted after reset
                            still counts if the combination is eligible. Coordinate with senders to finish pending
                            submissions and pause before resetting for a clean boundary.
                        </p>
                        {outcomeUnknown && (
                            <p role="alert" className="mt-4 font-semibold text-red-800">
                                We couldn’t confirm whether the reset completed. Cancel and refresh the evidence to
                                check before trying again.
                            </p>
                        )}
                        <div className="mt-4 flex flex-wrap justify-end gap-3">
                            <button
                                type="button"
                                className="min-h-11 px-3 font-semibold underline"
                                disabled={form.processing}
                                onClick={() => dialog.current?.close()}
                            >
                                Cancel
                            </button>
                            <button
                                type="button"
                                className="rounded-xl bg-red-800 px-4 py-3 font-semibold text-white disabled:opacity-60"
                                disabled={form.processing}
                                onClick={() =>
                                    form.delete(`/controls/${control.id}/evidence`, {
                                        onStart: () => {
                                            setOutcomeUnknown(false);
                                            setBusy(true);
                                        },
                                        onNetworkError: () => {
                                            setOutcomeUnknown(true);
                                            return false;
                                        },
                                        onFinish: () => setBusy(false),
                                        preserveScroll: (page) => !page.props.errors.confirmed,
                                        onError: () => dialog.current?.close(),
                                    })
                                }
                            >
                                Confirm reset
                            </button>
                        </div>
                    </>
                )}
            </dialog>
        </>
    );
}
