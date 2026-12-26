import type { Choice } from './evidence';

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

export type ReportContext = {
    control: Choice;
    variants: Choice[];
    generatedAt: number;
};

export type ReportPopulation = {
    modelOptions: Choice[];
    conditionOptions: Choice[];
    modelIds: string[];
    conditionIds: string[];
};
