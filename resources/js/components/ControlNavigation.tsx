import { Link } from '@inertiajs/react';

const destinations = {
    Experiment: '',
    Evidence: '/evidence',
    Rankings: '/rankings',
    Compare: '/compare',
};

type ControlNavigationProps = {
    controlId: string;
    current: keyof typeof destinations;
    compareHref?: string;
};

export function ControlNavigation({ controlId, current, compareHref }: ControlNavigationProps) {
    return (
        <nav aria-label="Control" className="flex flex-wrap gap-x-5 font-semibold text-[#15695f]">
            <Link className="py-3 underline" href="/">
                Controls
            </Link>
            {Object.entries(destinations).map(([label, suffix]) => (
                <Link
                    key={label}
                    href={label === 'Compare' && compareHref ? compareHref : `/controls/${controlId}${suffix}`}
                    aria-current={current === label ? 'page' : undefined}
                    className={current === label ? 'py-3 text-slate-900' : 'py-3 underline'}
                >
                    {label}
                </Link>
            ))}
        </nav>
    );
}
