import { useEffectEvent, useLayoutEffect, useState } from 'react';
import type { Choice } from '../types/evidence';
import type { ReportPopulation } from '../types/results';
import { router, usePage } from '@inertiajs/react';

export function usePresentation() {
    const [path, search] = usePage().url.split('?');
    const query = reportQuery(search);
    function present(preferences: Record<string, string>) {
        for (const [key, value] of Object.entries(preferences)) query.set(key, value);
        router.push({ url: `${path}?${query}`, preserveState: true, preserveScroll: true });
    }
    return { query, present };
}

export function pendingVariant(variants: Choice[], requested: string | null, exclude?: string | null) {
    return (
        variants.find((v) => v.id !== exclude && (requested === null ? !v.archived : v.id === requested))?.id ?? null
    );
}

export function compareHref(
    path: string,
    baseline: string | null,
    { query, modelIds, conditionIds }: ReturnType<typeof useReportSelection>,
) {
    const selection = new URLSearchParams();
    if (baseline || query.has('variant')) selection.set('baseline', baseline ?? 'none');
    if (query.has('models')) selection.set('models', modelIds.join(',') || 'none');
    if (query.has('conditions')) selection.set('conditions', conditionIds.join(',') || 'none');
    return path + '/compare' + (selection.size ? '?' + selection : '');
}

export function useReportSelection(population: ReportPopulation) {
    const [path, search] = usePage().url.split('?');
    const [pending, setPending] = useState<URLSearchParams | null>(null);
    const [failed, setFailed] = useState(false);
    const query = pending ?? reportQuery(search);
    function update(changes?: Record<string, string>) {
        const next = new URLSearchParams(changes ? query : '');
        for (const [key, value] of Object.entries(changes ?? {})) next.set(key, value || 'none');
        load(next);
    }
    function load(next: URLSearchParams, replace = false) {
        setPending(next);
        setFailed(false);
        router.get(
            path + (next.size ? '?' + next : ''),
            {},
            {
                replace,
                preserveState: true,
                preserveScroll: true,
                onNetworkError: () => {
                    setFailed(true);
                    return false;
                },
                onFinish: () => setPending((current) => (current === next ? null : current)),
            },
        );
    }
    const reopen = useEffectEvent(() => load(reportQuery(search), true));
    useLayoutEffect(() => {
        // Inertia emits history navigation immediately after mounting the restored page.
        const unsubscribe = router.on('navigate', ({ detail }) => {
            if (detail.type === 'history') reopen();
        });
        function onShow(event: PageTransitionEvent) {
            if (event.persisted) reopen();
        }
        window.addEventListener('pageshow', onShow);
        return () => {
            unsubscribe();
            window.removeEventListener('pageshow', onShow);
        };
    }, []);

    function ids(key: string, options: Choice[], selected: string[]) {
        if (!pending) return selected;
        const explicit = pending.get(key)?.split(',');
        return options
            .filter((option) => (explicit ? explicit.includes(option.id) : !option.archived))
            .map((option) => option.id);
    }
    function unavailable(key: string, ids: (string | null)[]) {
        const requested = new Set(query.get(key)?.split(','));
        requested.delete('none');
        requested.delete('');
        for (const id of ids) if (id) requested.delete(id);
        return pending ? 0 : requested.size;
    }
    return {
        query,
        unavailable,
        update,
        failed,
        pending,
        custom: query.has('models') || query.has('conditions'),
        modelIds: ids('models', population.modelOptions, population.modelIds),
        conditionIds: ids('conditions', population.conditionOptions, population.conditionIds),
    };
}

function reportQuery(search: string) {
    const query = new URLSearchParams(search);
    for (const key of new Set(query.keys())) {
        if (
            !['variant', 'baseline', 'alternative', 'models', 'conditions', 'view', 'sort', 'direction'].includes(key)
        ) {
            query.delete(key);
        }
    }
    return query;
}
