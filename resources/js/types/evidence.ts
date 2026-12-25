export type Choice = { id: string; name: string; archived: boolean };
export type Choices = { models: Choice[]; conditions: Choice[]; variants: Choice[] };
export type Combination = { modelId: string; conditionId: string; variantId: string };

export type EvidenceRow = Combination & {
    freshness: string;
    acceptableMs: string;
    unacceptableMs: string;
    toAcceptable: string;
    toUnacceptable: string;
    model: string;
    modelArchived: boolean;
    condition: string;
    conditionArchived: boolean;
    variant: string;
    variantArchived: boolean;
};

export type EvidenceActions = { busy: boolean; setBusy: (busy: boolean) => void };
