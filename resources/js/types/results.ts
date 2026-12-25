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
