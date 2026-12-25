type Choice = { id: string; name: string; archived: boolean };
export type Choices = { models: Choice[]; conditions: Choice[]; variants: Choice[] };
export type Combination = { modelId: string; conditionId: string; variantId: string };
