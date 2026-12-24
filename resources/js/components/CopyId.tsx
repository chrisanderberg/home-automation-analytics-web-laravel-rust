import { useState } from 'react';

export default function CopyId({ id, label }: { id: string; label: string }) {
    const [result, setResult] = useState<'pending' | 'copied' | 'failed'>();

    async function copy() {
        setResult('pending');
        try {
            await navigator.clipboard.writeText(id);
            setResult('copied');
        } catch {
            setResult('failed');
        }
    }

    return (
        <div className="text-sm">
            <button
                type="button"
                className="min-h-11 font-semibold text-[#15695f] underline underline-offset-4"
                aria-label={`Copy ID for ${label}`}
                disabled={result === 'pending'}
                onClick={copy}
            >
                Copy ID
            </button>
            <span role="status" className="ml-2">
                {result === 'copied' && (
                    <>
                        Copied<span className="sr-only"> ID for {label}</span>
                    </>
                )}
                {result === 'failed' && 'Copy failed. Select and copy the ID below.'}
            </span>
            {result === 'failed' && (
                <input
                    readOnly
                    value={id}
                    aria-label={`ID for ${label}`}
                    onFocus={(event) => event.currentTarget.select()}
                    onClick={(event) => event.currentTarget.select()}
                    className="block w-full min-w-0 rounded border p-2 font-mono text-base"
                />
            )}
        </div>
    );
}
