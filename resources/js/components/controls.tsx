import { useForm } from '@inertiajs/react';
import { useId } from 'react';

export const action =
    'inline-flex cursor-pointer rounded-xl bg-[#15695f] px-5 py-3 font-semibold text-white hover:bg-[#11564e] disabled:opacity-60';

export function MetadataForm({ kind, url, close }: { kind: string; url: string; close: () => void }) {
    const form = useForm({ name: '', description: '' });
    const nameHelp = useId();
    const descriptionHelp = useId();
    return (
        <form
            className="space-y-4 rounded-2xl bg-white p-6 shadow-sm"
            onSubmit={(event) => {
                event.preventDefault();
                form.post(url, { preserveScroll: kind !== 'control', onSuccess: close });
            }}
        >
            <h2 className="text-xl font-semibold">New {kind}</h2>
            <p>
                Use simple labels and descriptions. Leave out credentials, personal observations and sensitive household
                details.
            </p>
            <label className="block font-semibold">
                Name
                <input
                    name="name"
                    className="mt-2 block w-full rounded-lg border p-3 font-normal"
                    value={form.data.name}
                    onChange={(event) => form.setData('name', event.target.value)}
                    aria-invalid={!!form.errors.name}
                    aria-describedby={nameHelp}
                />
            </label>
            <p id={nameHelp} className="text-sm">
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
                    aria-describedby={descriptionHelp}
                />
            </label>
            <p id={descriptionHelp} className="text-sm">
                Up to 2,000 characters.
            </p>
            {form.errors.description && (
                <p role="alert" className="text-red-800">
                    {form.errors.description}
                </p>
            )}
            <div className="flex flex-wrap gap-4">
                <button type="submit" className={action} disabled={form.processing}>
                    Save {kind}
                </button>
                <button
                    type="button"
                    className="cursor-pointer p-2 underline"
                    disabled={form.processing}
                    onClick={() => {
                        form.reset();
                        form.clearErrors();
                        close();
                    }}
                >
                    Cancel
                </button>
            </div>
        </form>
    );
}

export function Missing({ types }: { types: string[] }) {
    return types.map((kind) => (
        <p key={kind}>
            Missing {kind === 'evaluation variant' ? 'an' : 'a'} {kind}
        </p>
    ));
}
