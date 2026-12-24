import { Link } from '@inertiajs/react';
import { action, MetadataForm, Missing, useArchiveFilter } from '../../components/controls';
import { useState } from 'react';

type Summary = {
    id: string;
    name: string;
    status: string;
    missing: string[];
    hasEvidence: boolean;
    models: number;
    conditions: number;
    variants: number;
};

export default function Index({ controls }: { controls: Summary[] }) {
    const [creating, setCreating] = useState(false);
    const { visible, filter } = useArchiveFilter('controls', controls, (entry) => entry.status === 'Archived');
    const empty = controls.length === 0;
    return (
        <div className="min-h-screen bg-[#f6f5f0] text-[#192f38]">
            <main className="mx-auto max-w-3xl px-5 py-9">
                <p className="font-semibold text-[#15695f]">Home Automation Analytics</p>
                <h1 className="mt-7 font-serif text-5xl">Controls</h1>
                <p className="mt-3 mb-6">
                    Everyone who can reach this installation can view and manage these controls.
                </p>
                {creating ? (
                    <MetadataForm kind="control" url="/controls" close={() => setCreating(false)} />
                ) : (
                    <button type="button" className={action} onClick={() => setCreating(true)}>
                        {empty ? 'Create your first control' : 'Create control'}
                    </button>
                )}
                {empty && !creating && (
                    <p className="mt-5">
                        Start with a behavior such as evening lighting. Each control starts with the All condition and
                        Default evaluation variant.
                    </p>
                )}
                {filter}
                <ul className="mt-6 space-y-3">
                    {visible.map((control) => (
                        <li key={control.id}>
                            <Link
                                href={`/controls/${control.id}`}
                                className="block rounded-2xl bg-white p-6 shadow-sm hover:ring-2 hover:ring-teal-700"
                            >
                                <div className="flex flex-wrap items-center justify-between gap-2">
                                    <span className="text-xl font-semibold wrap-anywhere">{control.name}</span>
                                    <span
                                        className={`rounded-full px-3 py-1 text-sm ${control.status === 'Ready' ? 'bg-teal-100 text-teal-950' : 'bg-amber-100 text-amber-950'}`}
                                    >
                                        {control.status}
                                    </span>
                                </div>
                                <p className="mt-3">
                                    {control.models} {control.models === 1 ? 'model' : 'models'} · {control.conditions}{' '}
                                    {control.conditions === 1 ? 'condition' : 'conditions'} · {control.variants}{' '}
                                    {control.variants === 1 ? 'evaluation variant' : 'evaluation variants'}
                                </p>
                                {control.hasEvidence && <p className="mt-2 text-sm font-semibold">Has evidence</p>}
                                <Missing types={control.missing} />
                            </Link>
                        </li>
                    ))}
                </ul>
                <aside className="mt-9 border-t border-stone-300 pt-5">
                    <Link className="font-semibold text-[#15695f] underline" href="/comparison">
                        Synthetic lighting comparison
                    </Link>
                    <p className="mt-1 text-sm">Explore a separate example without adding any controls.</p>
                </aside>
            </main>
        </div>
    );
}
