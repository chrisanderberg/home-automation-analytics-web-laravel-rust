import type { ReactNode } from 'react';
import type { RankScale } from '../types/results';

function color(position: number) {
    const red = Math.round(71 + 184 * Math.min(1, position * 2));
    const green = Math.round(224 - 120 * Math.max(0, position * 2 - 1));
    return `rgb(${red}, ${green}, 102)`;
}

export function rankScale(ranks: (number | null)[]): RankScale {
    const counts = new Map<number, number>();
    let eligible = 0;
    for (const rank of ranks) {
        if (rank === null) continue;
        counts.set(rank, (counts.get(rank) ?? 0) + 1);
        eligible++;
    }
    return {
        eligible,
        counts,
        fill(rank: number) {
            return color((rank - 1 + counts.get(rank)! / 2) / eligible);
        },
    };
}

export function RankBadge({ scale, rank, children }: { scale: RankScale; rank: number; children?: ReactNode }) {
    return (
        <span
            className="inline-block rounded px-2 font-semibold text-[#192f38] tabular-nums"
            style={{ backgroundColor: scale.fill(rank) }}
        >
            {children ?? rank}
        </span>
    );
}

export function RankLegend() {
    return (
        <p className="mt-3 flex items-center gap-2 text-sm">
            Best rank
            <span
                aria-hidden="true"
                className="h-3 w-24 rounded"
                style={{ background: `linear-gradient(to right, ${color(0)}, ${color(0.5)}, ${color(1)})` }}
            />
            Worst rank
        </p>
    );
}
