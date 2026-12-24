import { Link, useForm } from '@inertiajs/react';
import { useState } from 'react';

type Summary = {
    id: string;
    name: string;
    status: string;
    models: number;
    conditions: number;
    variants: number;
};

export default function Index({ controls }: { controls: Summary[] }) {
    const [creating, setCreating] = useState(false);
    const form = useForm({ name: '', description: '' });
    const empty = controls.length === 0;
    const action =
        'inline-flex cursor-pointer rounded-xl bg-[#15695f] px-5 py-3 font-semibold text-white hover:bg-[#11564e] disabled:opacity-60';

    return (
        <div className="min-h-screen bg-[#f6f5f0] text-[#192f38]">
            <main className="mx-auto max-w-3xl px-5 py-9">
                <p className="font-semibold text-[#15695f]">Home Automation Analytics</p>
                <h1 className="mt-7 font-serif text-5xl">Controls</h1>
                <p className="mt-3 mb-6">
                    Everyone who can reach this installation can view and manage these controls.
                </p>
                {creating ? (
                    <form
                        className="space-y-4 rounded-2xl bg-white p-6 shadow-sm"
                        onSubmit={(event) => {
                            event.preventDefault();
                            form.post('/controls');
                        }}
                    >
                        <h2 className="text-xl font-semibold">New control</h2>
                        <p>
                            Use simple labels for the behavior you want to evaluate. Leave out credentials, personal
                            observations and sensitive household details.
                        </p>
                        <label className="block font-semibold">
                            Name
                            <input
                                name="name"
                                className="mt-2 block w-full rounded-lg border p-3 font-normal"
                                value={form.data.name}
                                onChange={(event) => form.setData('name', event.target.value)}
                                aria-invalid={!!form.errors.name}
                                aria-describedby="name-help"
                            />
                        </label>
                        <p id="name-help" className="text-sm">
                            Up to 100 characters. Extra spaces are collapsed.
                        </p>
                        {form.errors.name && (
                            <p role="alert" className="text-red-800">
                                {form.errors.name}
                            </p>
                        )}
                        <label className="block font-semibold">
                            Description (optional)
                            <textarea
                                name="description"
                                className="mt-2 block w-full rounded-lg border p-3 font-normal"
                                value={form.data.description}
                                onChange={(event) => form.setData('description', event.target.value)}
                                aria-invalid={!!form.errors.description}
                                aria-describedby="description-help"
                            />
                        </label>
                        <p id="description-help" className="text-sm">
                            Up to 2,000 characters.
                        </p>
                        {form.errors.description && (
                            <p role="alert" className="text-red-800">
                                {form.errors.description}
                            </p>
                        )}
                        <div className="flex flex-wrap gap-4">
                            <button type="submit" className={action} disabled={form.processing}>
                                Save control
                            </button>
                            <button
                                type="button"
                                className="cursor-pointer p-2 underline"
                                disabled={form.processing}
                                onClick={() => {
                                    form.reset();
                                    form.clearErrors();
                                    setCreating(false);
                                }}
                            >
                                Cancel
                            </button>
                        </div>
                    </form>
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
                <ul className="mt-6 space-y-3">
                    {controls.map((control) => (
                        <li key={control.id}>
                            <Link
                                href={`/controls/${control.id}`}
                                className="block rounded-2xl bg-white p-6 shadow-sm hover:ring-2 hover:ring-teal-700"
                            >
                                <div className="flex flex-wrap items-center justify-between gap-2">
                                    <span className="text-xl font-semibold wrap-anywhere">{control.name}</span>
                                    <span className="rounded-full bg-amber-100 px-3 py-1 text-sm text-amber-950">
                                        {control.status}
                                    </span>
                                </div>
                                <p className="mt-3">
                                    {control.models} models · {control.conditions} condition · {control.variants}{' '}
                                    evaluation variant
                                </p>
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
