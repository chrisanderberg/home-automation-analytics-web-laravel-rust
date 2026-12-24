import { Link } from '@inertiajs/react';
import { useState } from 'react';
import { Evening } from '../welcome/evening';

const windows = { tight: '±5 min', wide: '±30 min' };
type Timing = keyof typeof windows;
type Scores = Record<Timing, number>;
type Props = { control: string; sunset: Scores; fixed: Scores };

export default function Welcome({ control, sunset, fixed }: Props) {
    const [timing, setTiming] = useState<Timing>('tight');
    const models = [
        { name: 'Sunset', score: sunset[timing], color: 'bg-[#d66940]' },
        { name: 'Fixed time', score: fixed[timing], color: 'bg-[#188075]' },
    ].sort((a, b) => b.score - a.score);

    return (
        <div className="min-h-screen bg-[#f6f5f0] text-[#192f38]">
            <header className="mx-auto flex max-w-5xl items-center justify-between gap-4 px-5 py-6 sm:py-9">
                <div className="flex items-center gap-3">
                    <svg
                        aria-hidden="true"
                        viewBox="0 0 32 32"
                        className="size-9 shrink-0"
                        fill="none"
                        stroke="currentColor"
                        strokeWidth="2.5"
                        strokeLinejoin="round"
                    >
                        <path d="M3 28V13L16 3l13 10v15H3Z" />
                        <path d="M10 23v-6m6 6V11m6 12v-9" stroke="#188075" />
                    </svg>
                    <p className="font-semibold leading-tight tracking-tight sm:text-xl">Home Automation Analytics</p>
                </div>
                <span className="shrink-0 rounded-full bg-[#deeae4] px-3 py-1.5 text-xs font-semibold text-[#225e51] sm:text-sm">
                    Synthetic example
                </span>
            </header>
            <main className="mx-auto max-w-5xl px-4 pb-10 sm:px-5">
                <section className="relative isolate overflow-hidden rounded-t-3xl bg-[#192b42] px-6 pt-7 pb-28 text-white sm:px-12 md:py-12">
                    <Evening className="absolute right-0 bottom-0 -z-10 h-32 max-w-none max-md:mask-t-from-70% md:h-full md:w-[65%] md:max-lg:mask-l-from-65% md:max-lg:mask-l-to-85% " />
                    <h1 className="font-serif text-4xl tracking-tight sm:text-5xl">{control}</h1>
                    <p className="mt-4 max-w-sm text-base md:max-lg:max-w-xs leading-relaxed text-slate-100 sm:text-lg">
                        Compare lighting strategies as you change what counts as success.
                    </p>
                </section>
                <section className="rounded-b-3xl bg-white px-6 py-7 shadow-sm ring-1 ring-black/5 sm:px-12 sm:py-9">
                    <div className="flex flex-wrap items-center justify-between gap-5 border-b border-slate-200 pb-7">
                        <div>
                            <h2 className="text-xl font-semibold tracking-tight">Acceptable timing window</h2>
                            <p className="mt-1 text-sm text-slate-600 sm:text-base">
                                How early or late can the lights turn on?
                            </p>
                        </div>
                        <fieldset className="grid w-full grid-cols-2 rounded-xl bg-slate-100 p-1 sm:w-auto">
                            <legend className="sr-only">Acceptable timing window</legend>
                            {(['tight', 'wide'] as const).map((key) => (
                                <label key={key} className="relative cursor-pointer">
                                    <input
                                        className="peer sr-only"
                                        type="radio"
                                        name="timing"
                                        checked={timing === key}
                                        onChange={() => setTiming(key)}
                                    />
                                    <span className="block rounded-lg px-4 py-3 text-center text-sm font-semibold peer-checked:bg-[#19394a] peer-checked:text-white peer-focus-visible:outline-3 peer-focus-visible:outline-offset-2 peer-focus-visible:outline-teal-600 sm:px-7">
                                        {windows[key]}
                                    </span>
                                </label>
                            ))}
                        </fieldset>
                    </div>
                    <div className="mt-7 flex items-center justify-between text-xs font-semibold tracking-wider text-slate-600 uppercase">
                        <h2>Rank</h2>
                        <p>Stationary acceptability</p>
                    </div>
                    <div aria-live="polite" aria-atomic="true">
                        <ol className="mt-5 space-y-5">
                            {models.map(({ name, score, color }, index) => (
                                <li key={name} className="flex items-center gap-4 sm:gap-6">
                                    <span className="font-serif text-3xl text-slate-500">{index + 1}</span>
                                    <div className="grow">
                                        <div className="flex justify-between text-lg font-semibold">
                                            <span>{name}</span>
                                            <span>{score}%</span>
                                        </div>
                                        <div className="mt-2 h-2.5 rounded-full bg-slate-100">
                                            <div
                                                className={`h-full rounded-full ${color}`}
                                                style={{ width: `${score}%` }}
                                            />
                                        </div>
                                    </div>
                                </li>
                            ))}
                        </ol>
                        <p className="mt-7 rounded-xl bg-[#edf4f1] px-5 py-4 text-[#184f4b]">
                            <strong>
                                {models[0].name} leads by {models[0].score - models[1].score} percentage points.
                            </strong>{' '}
                            {timing === 'tight'
                                ? 'Try the wider window to see if the lead holds.'
                                : 'Fixed time moves from second to first with more leeway.'}
                        </p>
                    </div>
                    <p className="mt-5 text-sm leading-relaxed text-slate-600">
                        Both models cover all days. Each percentage estimates the long-run chance that the lighting is
                        acceptable.
                    </p>
                </section>
                <Link className="mt-6 inline-block font-semibold underline" href="/">
                    Controls
                </Link>
            </main>
        </div>
    );
}
