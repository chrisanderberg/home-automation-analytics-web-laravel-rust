import { spawnSync } from 'node:child_process';
import { lstatSync, readFileSync } from 'node:fs';
import { DatabaseSync } from 'node:sqlite';
import assert from 'node:assert/strict';
import { chromium, type Browser, type Locator, type Page, type Route } from 'playwright';

let step = 'read journey arguments';

async function backgrounds(labels: Locator) {
    return labels.evaluateAll((nodes) => nodes.map((node) => getComputedStyle(node).backgroundColor));
}

async function holdReport(page: Page, pattern: string, change: () => Promise<unknown>) {
    const request = Promise.withResolvers<Route>();
    await page.route(pattern, (route) => request.resolve(route), { times: 1 });
    await Promise.all([page.waitForRequest(pattern), change()]);
    return request.promise;
}

async function refreshReport(page: Page, hasTouch: boolean) {
    const url = page.url();
    const generated = page.locator('time');
    const before = await generated.getAttribute('datetime');
    const refresh = page.getByRole('button', { name: 'Refresh report' });
    if (hasTouch) await refresh.tap();
    else await refresh.press('Enter');
    await page.locator(`time:not([datetime="${before}"])`).waitFor();
    assert.equal(page.url(), url);
}

async function navigateControl(page: Page, hasTouch: boolean, destination: string) {
    step = `navigate within the control to ${destination}`;
    const control = new URL(page.url()).pathname.split('/')[2];
    const navigation = page.getByRole('navigation', { name: 'Control' });
    const link = navigation.getByRole('link', { name: destination, exact: true });
    if (hasTouch) await link.tap();
    else await link.press('Enter');
    const suffix = destination === 'Experiment' ? '' : `/${destination.toLowerCase()}`;
    await page.waitForURL((url) => url.pathname === `/controls/${control}${suffix}`);
    await link.and(page.locator('[aria-current="page"]')).waitFor();
}

type EvidenceContribution = {
    control_id: string;
    model_id: string;
    condition_id: string;
    variant_id: string;
    acceptable_ms: number;
    unacceptable_ms: number;
    to_acceptable: number;
    to_unacceptable: number;
};

async function submitEvidence(page: Page, data: EvidenceContribution) {
    const response = await page.request.post(new URL('/api/v1/evidence', page.url()).href, {
        headers: {
            Authorization: `Bearer ${process.env.ANALYTICS_API_TOKEN}`,
            'Idempotency-Key': crypto.randomUUID(),
        },
        data,
    });
    assert.equal(response.status(), 204);
}

async function downloadEvidence(page: Page, hasTouch: boolean) {
    return (await downloadCsv(page, hasTouch)).trimEnd().split('\r\n');
}

async function downloadCsv(page: Page, hasTouch: boolean) {
    step = 'download complete evidence and check spreadsheet guidance';
    const link = page.getByRole('link', { name: 'Download full control CSV' });
    await page.getByText(/spreadsheets may interpret names as formulas.*import text columns as text/i).waitFor();
    const pending = page.waitForEvent('download');
    if (hasTouch) await link.tap();
    else await link.press('Enter');
    const download = await pending;
    const id = new URL(page.url()).pathname.split('/')[2];
    assert.match(download.suggestedFilename(), new RegExp(`^evidence-${id}-[0-9]{8}T[0-9]{6}Z[.]csv$`));
    const csv = readFileSync(await download.path(), 'utf8');
    await download.delete();
    return csv;
}

async function assertFieldError(field: Locator, alert: Locator, help?: string | null) {
    await alert.waitFor();
    assert.equal(await field.getAttribute('aria-invalid'), 'true');
    const error = await alert.getAttribute('id');
    assert(error);
    assert.equal(await field.getAttribute('aria-describedby'), help ? `${help} ${error}` : error);
    assert.equal(await field.page().locator(`[id="${error}"]`).count(), 1);
}

async function collection(page: Page, url: URL) {
    step = 'load Controls';
    assert.equal((await page.goto(url.href))?.status(), 200);
    await page.getByRole('heading', { name: 'Controls', exact: true }).waitFor();
    assert.equal(await page.locator('a[href="/comparison"]').count(), 0);
    step = 'Tab to create control';
    await page.keyboard.press('Tab');
    const create = page.getByRole('button', { name: /^Create (your first )?control$/ });
    assert(await create.evaluate((element) => element.matches(':focus-visible')));
    assert(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth));
}

async function copyId(page: Page, label: string, hasTouch: boolean) {
    step = `copy ID for ${label}`;
    const button = page.getByRole('button', { name: `Copy ID for ${label}`, exact: true });
    if (hasTouch) await button.tap();
    else await button.press('Enter');
    await page
        .getByRole('status')
        .filter({ hasText: `Copied ID for ${label}` })
        .waitFor();
    return page.evaluate(() => navigator.clipboard.readText());
}

async function manualCopy(page: Page, hasTouch: boolean, expected: string, unavailable: boolean) {
    step = unavailable ? 'copy manually without clipboard access' : 'recover from rejected clipboard write';
    await page.evaluate((missing) => {
        Object.defineProperty(navigator, 'clipboard', {
            configurable: true,
            value: missing
                ? undefined
                : { writeText: () => Promise.reject(new DOMException('Denied', 'NotAllowedError')) },
        });
    }, unavailable);
    const button = page.getByRole('button', { name: 'Copy ID for model Sunset' });
    if (hasTouch) await button.tap();
    else await button.press('Space');
    await page.getByRole('status').filter({ hasText: 'Copy failed' }).waitFor();
    const field = page.getByRole('textbox', { name: 'ID for model Sunset' });
    assert.equal(await field.inputValue(), expected);
    if (hasTouch) await field.tap();
    else await field.focus();
    assert.equal(
        await field.evaluate((input: HTMLInputElement) =>
            input.value.slice(input.selectionStart!, input.selectionEnd!),
        ),
        expected,
    );
    assert(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth));
}

async function cancelUnconfirmedReset(page: Page) {
    const dialog = page.getByRole('dialog');
    await dialog.getByRole('button', { name: 'Confirm reset' }).click();
    const alert = dialog.getByRole('alert');
    await alert.waitFor();
    assert.match(await alert.innerText(), /couldn’t confirm.*reset.*cancel.*refresh.*before trying again/is);
    await dialog.getByRole('button', { name: 'Cancel' }).click();
}

async function resetDuringIngestion(page: Page, copied: Map<string, string>, hasTouch: boolean) {
    step = 'review evidence before a second contribution arrives';
    const submit = async (
        variant = 'Strict',
        [acceptable_ms, unacceptable_ms, to_acceptable, to_unacceptable] = [1200, 3400, 5, 7],
        condition = 'Rainy',
    ) => {
        await submitEvidence(page, {
            control_id: copied.get('control Porch lighting')!,
            model_id: copied.get('model Sunset')!,
            condition_id: copied.get(`condition ${condition}`)!,
            variant_id: copied.get(`evaluation variant ${variant}`)!,
            acceptable_ms,
            unacceptable_ms,
            to_acceptable,
            to_unacceptable,
        });
    };
    await navigateControl(page, hasTouch, 'Rankings');
    const variant = page.getByRole('combobox', { name: 'Evaluation variant' });
    assert.equal(await variant.inputValue(), copied.get('evaluation variant Default'));
    assert.equal(await page.getByRole('cell', { name: 'No evidence' }).count(), 2);
    await submit();
    const rows = await downloadEvidence(page, hasTouch);
    assert.equal(rows.length, 5);
    assert(rows.some((row) => row.endsWith(',Strict,false,1200,3400,5,7')));
    assert.equal(rows.filter((row) => row.endsWith(',0,0,0,0')).length, 3);
    step = 'switch rankings from the first active variant to Strict';
    await variant.selectOption({ label: 'Strict' });
    await page.getByRole('cell', { name: /20\.13%.*Rank 1/ }).waitFor();
    assert.equal(await page.getByRole('cell', { name: 'No evidence' }).count(), 1);

    step = 'navigate the rankings matrix with pinned model and condition headings';
    const matrix = page.getByRole('region', { name: 'Rankings matrix' });
    await matrix.waitFor();
    const model = matrix.getByRole('rowheader', { name: 'Sunset' });
    const rainy = matrix.getByRole('columnheader', { name: 'Rainy' });
    assert.equal(await rainy.evaluate((element) => getComputedStyle(element).position), 'sticky');
    if (hasTouch) {
        const before = await model.boundingBox();
        await matrix.evaluate((element) => (element.scrollLeft = element.scrollWidth));
        assert(await matrix.evaluate((element) => element.scrollLeft > 0));
        assert.equal((await model.boundingBox())?.x, before?.x);
    } else {
        await matrix.focus();
        await page.keyboard.press('ArrowRight');
        assert(await matrix.evaluate((element) => element.matches(':focus-visible')));
    }
    await page.getByRole('cell', { name: /20\.13%.*Rank 1.*Top rank/ }).waitFor();

    step = 'keep keyboard focus clear of sticky rankings headings';
    const matrixButtons = matrix.getByRole('button', { name: /Inspect/ });
    const viewport = page.viewportSize()!;
    await matrix.focus();
    for (const [index, key] of [
        [0, 'Tab'],
        [1, 'Tab'],
        [0, 'Shift+Tab'],
    ] as const) {
        if (key === 'Shift+Tab' && hasTouch) {
            step = 'tab back below the sticky condition headings in a short viewport';
            await page.setViewportSize({ ...viewport, height: 220 });
            await matrix.evaluate((element) => (element.scrollTop = element.scrollHeight));
            assert(await matrix.evaluate((element) => element.scrollTop > 0));
        }
        await page.keyboard.press(key);
        await assertFocusedButton(matrixButtons.nth(index));
    }

    if (hasTouch) await page.setViewportSize(viewport);

    step = 'switch to a compact list and reorder the same ranked and missing results';
    await submit('Strict', undefined, 'All');
    const list = page.getByRole('button', { name: 'List', exact: true });
    if (hasTouch) await list.tap();
    else {
        await matrix.press('Shift+Tab');
        assert(await list.evaluate((element) => element.matches(':focus-visible')));
        await page.keyboard.press('Space');
    }
    const items = page.getByRole('list', { name: 'Rankings' }).getByRole('listitem');
    await items.first().waitFor();
    const ranked = /Sunset.*Rainy.*20\.13%.*Rank 1.*Top rank/s;
    const missing = /Sunset.*All.*No evidence/s;
    assert.equal(await items.count(), 2);
    assert.match(await items.first().innerText(), ranked);
    assert.match(await items.last().innerText(), missing);
    assert.deepEqual(await backgrounds(items.getByText(/^Rank /)), ['rgb(255, 224, 102)']);
    assert.deepEqual(await backgrounds(items.getByText('No evidence', { exact: true })), ['rgba(0, 0, 0, 0)']);
    await page.getByRole('combobox', { name: 'Sort by' }).selectOption({ label: 'Condition' });
    step = 'bookmark the Rankings list with its sort order';
    await page.waitForURL(/sort=condition/);
    assert.equal(new URL(page.url()).searchParams.get('view'), 'list');
    assert.equal(new URL(page.url()).searchParams.get('sort'), 'condition');
    assert.match(await items.first().innerText(), missing);
    assert.match(await items.last().innerText(), ranked);
    assert(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth));
    step = 'inspect the displayed missing result after a contribution arrives';
    const inspectAll = items.first().getByRole('button', { name: 'Inspect Sunset / All' });
    if (hasTouch) await inspectAll.tap();
    else await inspectAll.press('Enter');
    await page.getByRole('dialog').getByText('No evidence.').waitFor();
    await page.getByRole('button', { name: 'Close', exact: true }).click();
    const grid = page.getByRole('button', { name: 'Matrix', exact: true });
    if (hasTouch) await grid.tap();
    else await grid.press('Enter');
    await matrix.getByRole('cell', { name: /20\.13%.*Rank 1/ }).waitFor();
    assert.equal(await matrix.getByRole('cell', { name: 'No evidence' }).count(), 1);

    step = 'refresh to see both tied leaders and retain their ranks when sorted';
    await refreshReport(page, hasTouch);
    const leader = /20\.13%.*Rank 1.*Top rank/;
    await matrix.waitFor();
    assert.equal(await matrix.getByRole('cell', { name: leader }).count(), 2);
    assert.deepEqual(await backgrounds(matrix.getByText(/^Rank /)), ['rgb(255, 224, 102)', 'rgb(255, 224, 102)']);
    step = 'reopen the sorted Rankings list with current evidence through Back';
    await page.goBack();
    await items.filter({ hasText: leader }).nth(1).waitFor();
    assert.equal(new URL(page.url()).searchParams.get('sort'), 'condition');
    assert.equal(await variant.inputValue(), copied.get('evaluation variant Strict'));

    const sortedRankings = page.url();
    const generated = await page.locator('time').getAttribute('datetime');
    await navigateControl(page, hasTouch, 'Experiment');
    step = 'regenerate Rankings when returning from Experiment';
    await page.goBack();
    await page.waitForURL(sortedRankings);
    await page.locator(`time:not([datetime="${generated}"])`).waitFor();
    await page.getByRole('combobox', { name: 'Sort by' }).selectOption({ label: 'Model' });
    assert.equal(await items.filter({ hasText: leader }).count(), 2);

    step = 'recover from an unavailable rankings variant';
    const staleReport = new URL(page.url());
    staleReport.searchParams.set('variant', crypto.randomUUID());
    await page.goto(staleReport.href);
    const warning = page.getByRole('alert').filter({ hasText: 'The selected evaluation variant is unavailable' });
    await warning.waitFor();
    assert.equal(await variant.inputValue(), '');
    assert.equal(await page.getByRole('table').count(), 0);
    step = 'explain stale model and condition choices without discarding valid selections';
    staleReport.searchParams.set('models', [copied.get('model Sunset'), crypto.randomUUID()].join(','));
    staleReport.searchParams.set('conditions', [copied.get('condition All'), crypto.randomUUID()].join(','));
    await page.goto(staleReport.href);
    await page.getByText(/Selected models unavailable: 1/).waitFor();
    await page.getByText(/Selected conditions unavailable: 1/).waitFor();
    await variant.selectOption({ label: 'Default' });
    await items.first().waitFor();
    await grid.click();
    await page.getByRole('table').waitFor();
    assert.equal(await warning.count(), 0);
    assert.equal(await page.getByRole('cell', { name: 'No evidence' }).count(), 1);
    await page.getByRole('button', { name: 'Restore defaults' }).click();
    await page.waitForURL(/rankings$/);
    assert.equal(await page.getByRole('cell', { name: 'No evidence' }).count(), 2);
    await navigateControl(page, hasTouch, 'Evidence');
    step = 'review evidence before a second contribution arrives';
    await page.getByRole('button', { name: 'Refresh evidence' }).click();
    const reset = page.getByRole('button', { name: 'Reset Sunset / Rainy / Strict' });
    const dialog = page.getByRole('dialog');
    const confirm = dialog.getByRole('button', { name: 'Confirm reset' });
    await page.getByRole('button', { name: 'Reset Sunset / All / Strict' }).click();
    await confirm.click();
    await dialog.waitFor({ state: 'hidden' });
    await reset.click();
    await dialog.getByText('1200 ms', { exact: true }).waitFor();
    await submit();
    step = 'require fresh review after ingestion conflicts with confirmation';
    await confirm.click();
    await page.getByRole('alert').filter({ hasText: 'Evidence changed' }).waitFor();
    assert.equal(await dialog.count(), 0);
    await reset.click();
    for (const value of ['2400 ms', '6800 ms', '10', '14']) {
        await dialog.getByText(value, { exact: true }).waitFor();
    }
    await confirm.click();
    await page.getByText('No evidence yet.').waitFor();
    await page.reload();
    await page.getByText('No evidence yet.').waitFor();

    step = 'inspect partial evidence from the displayed rankings';
    await submit('Default', [900, 0, 0, 0]);
    await navigateControl(page, hasTouch, 'Rankings');
    const inspect = async (...values: string[]) => {
        const open = page.getByRole('button', { name: 'Inspect Sunset / Rainy' });
        if (hasTouch) await open.tap();
        else await open.press('Enter');
        await dialog.waitFor();
        for (const value of values) assert((await dialog.innerText()).includes(value), value);
        if (hasTouch) await dialog.getByRole('button', { name: 'Close' }).tap();
        else await page.keyboard.press('Escape');
        await dialog.waitFor({ state: 'hidden' });
    };
    await page.getByText('Insufficient evidence').waitFor();
    await submit('Default', [0, 100, 1, 0]);
    await inspect('900 ms', '100.00%', 'No unacceptable time', 'Unavailable', 'No transitions');
    step = 'inspect one-direction estimates';
    await page.reload();
    await inspect('100.00%', 'No failures', '90.00%');
    const defaultReport = page.url();
    await submit('Strict', [900, 100, 0, 3]);
    await variant.selectOption({ label: 'Strict' });
    await page.getByText('0.00%', { exact: true }).waitFor();
    await inspect('0.00%', 'No recoveries', '90.00%');
    const strictReport = page.url();
    step = 'request Default with current evidence on Back';
    await submit('Default', [0, 0, 0, 3]);
    await Promise.all([page.waitForResponse(defaultReport), page.goBack()]);
    await page.getByText('75.00%', { exact: true }).waitFor();
    assert.equal(await variant.inputValue(), copied.get('evaluation variant Default'));
    step = 'request Strict again on Forward';
    await Promise.all([page.waitForResponse(strictReport), page.goForward()]);
    await page.getByText('0.00%', { exact: true }).waitFor();
    assert.equal(await variant.inputValue(), copied.get('evaluation variant Strict'));
    step = 'separate observed and stationary acceptability while contributions arrive';
    await variant.selectOption({ label: 'Default' });
    await page.getByText('75.00%', { exact: true }).waitFor();
    await submit('Default', [500, 0, 0, 0]);
    await inspect('900 ms', '100 ms', '3.333333 per second', '10 per second', '90.00%', '75.00000000%', 'Rank 1 of 1');
    await navigateControl(page, hasTouch, 'Experiment');
    await page.getByRole('link', { name: 'Evidence', exact: true }).click();
    for (const name of ['Default', 'Strict']) {
        await page.getByRole('button', { name: `Reset Sunset / Rainy / ${name}` }).click();
        await confirm.click();
        await dialog.waitFor({ state: 'hidden' });
    }
    await page.getByText('No evidence yet.').waitFor();

    step = 'review the same evidence in two sessions';
    await submit();
    await submit('Default');
    await page.reload();
    await reset.click();
    const peer = await isolatedPage(page.context().browser()!, new URL(page.url()), page.viewportSize(), hasTouch);
    await loseCommittedResetResponse(peer.page, page.url());
    await peer.close();

    step = 'reject the old confirmation after identical totals return';
    await submit();
    await confirm.click();
    await page.getByRole('alert').filter({ hasText: 'Evidence changed' }).waitFor();
    await page.reload();
    await reset.click();
    await dialog.getByText('1200 ms', { exact: true }).waitFor();
    await confirm.click();
    await page.getByRole('button', { name: 'Reset Sunset / Rainy / Default' }).click();
    await confirm.click();
    await page.getByText('No evidence yet.').waitFor();
}

async function loseCommittedResetResponse(page: Page, url: string) {
    step = 'lose the response after the server resets evidence';
    await page.goto(url);
    const reset = page.getByRole('button', { name: 'Reset Sunset / Rainy / Strict' });
    const unrelated = page.locator('tbody tr').filter({
        has: page.getByRole('button', { name: 'Reset Sunset / Rainy / Default' }),
    });
    const before = await unrelated.innerText();
    await reset.click();
    let redirected = false;
    await page.route(
        '**/evidence',
        async (route) => {
            if (route.request().method() === 'DELETE') {
                const response = await route.fetch({ maxRedirects: 0 }).catch(() => null);
                redirected = response?.status() === 303;
            }
            await route.abort();
        },
        { times: 1 },
    );
    await cancelUnconfirmedReset(page);
    step = 'verify the intercepted DELETE redirected before response loss';
    assert(redirected);
    step = 'refresh after cancellation and verify only the reviewed evidence cleared';
    await page.getByRole('button', { name: 'Refresh evidence' }).click();
    await reset.waitFor({ state: 'detached' });
    assert.equal(await unrelated.innerText(), before);
}

async function controls(page: Page, url: URL, hasTouch: boolean, database: string) {
    step = 'empty controls';
    await page.goto(url.href);
    const first = page.getByRole('button', { name: 'Create your first control' });
    await first.waitFor();
    await first.click();
    step = 'recover invalid draft';
    const name = page.getByLabel('Name', { exact: true });
    assert.equal(await name.getAttribute('aria-required'), 'true');
    const description = page.getByLabel('Description (optional)');
    const save = page.getByRole('button', { name: 'Save control' });
    const nameHelp = await name.getAttribute('aria-describedby');
    const descriptionHelp = await description.getAttribute('aria-describedby');
    assert(nameHelp && descriptionHelp);
    await description.fill('Synthetic schedule');
    await name.fill('   ');
    await save.click();
    await assertFieldError(name, page.getByRole('alert'), nameHelp);
    assert.equal(await description.inputValue(), 'Synthetic schedule');
    step = 'associate description error and clear name error';
    await name.fill(' Porch   lighting ');
    await description.fill('x'.repeat(2001));
    await save.click();
    await page.locator('textarea[aria-invalid=true]').waitFor();
    await assertFieldError(description, page.getByRole('alert'), descriptionHelp);
    assert.equal(await description.inputValue(), 'x'.repeat(2001));
    assert.equal(await name.getAttribute('aria-describedby'), nameHelp);
    assert.equal(await name.getAttribute('aria-invalid'), 'false');
    await description.fill('Synthetic schedule');
    await save.click();
    step = 'inspect defaults after reload';
    const heading = page.getByRole('heading', { name: 'Porch lighting' });
    await heading.waitFor();
    const detail = page.url();
    await page.reload();
    await heading.waitFor();
    for (const text of ['All', 'Default', 'Incomplete', 'Synthetic schedule', 'Missing a model']) {
        await page.getByText(text, { exact: true }).waitFor();
    }
    assert(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth));
    for (const view of ['Evidence', 'Rankings', 'Compare', 'Experiment']) {
        await navigateControl(page, hasTouch, view);
        await page.getByText('Porch lighting', { exact: true }).waitFor();
        assert(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth));
    }
    step = 'reopen from summary';
    await page.getByRole('link', { name: 'Controls' }).click();
    const summary = page.getByRole('link', { name: /Porch lighting/ });
    await summary.waitFor();
    assert.match(await summary.innerText(), /Incomplete[\s\S]*0 models[\s\S]*1 condition[\s\S]*1 evaluation variant/i);
    await summary.click();
    await heading.waitFor();
    assert.equal(page.url(), detail);
    for (const [kind, duplicate, label] of [
        ['condition', 'ALL', 'Rainy'],
        ['evaluation variant', 'default', 'Strict'],
        ['model', '   ', 'Sunset'],
    ]) {
        step = `recover invalid ${kind} and save`;
        await page.getByRole('button', { name: `Add ${kind}` }).click();
        const submit = page.getByRole('button', { name: `Save ${kind}` });
        await page.getByText(/Leave out credentials, personal observations and sensitive household details/).waitFor();
        await name.fill(duplicate);
        await description.fill(`Synthetic ${kind}`);
        await submit.click();
        await page.getByRole('alert').waitFor();
        assert.equal(await name.inputValue(), duplicate);
        assert.equal(await description.inputValue(), `Synthetic ${kind}`);
        assert(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth));
        await name.fill(label);
        await submit.click();
        await page.getByText(label, { exact: true }).waitFor();
        if (kind !== 'model') await page.getByText('Incomplete', { exact: true }).waitFor();
    }
    await page.context().grantPermissions(['clipboard-read', 'clipboard-write'], { origin: url.origin });
    const copied = new Map<string, string>();
    for (const label of [
        'control Porch lighting',
        'model Sunset',
        'condition Rainy',
        'condition All',
        'evaluation variant Strict',
        'evaluation variant Default',
    ]) {
        copied.set(label, await copyId(page, label, hasTouch));
    }
    step = 'confirm configuration and definitions after reload';
    await page.reload();
    for (const text of ['All', 'Default', 'Rainy', 'Strict', 'Sunset', 'Ready', 'Synthetic evaluation variant']) {
        await page.getByText(text, { exact: true }).waitFor();
    }
    assert(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth));
    await page.getByText(/without registration.*does not confirm that evidence is arriving/).waitFor();
    step = 'compare copied IDs with persisted entries';
    const { props } = JSON.parse(await page.locator('script[type="application/json"]').innerText());
    assert.equal(copied.get('control Porch lighting'), props.control.id);
    for (const [group, kind, label] of [
        ['models', 'model', 'Sunset'],
        ['conditions', 'condition', 'Rainy'],
        ['variants', 'evaluation variant', 'Strict'],
    ]) {
        const entry = props[group].find((item: { name: string }) => item.name === label);
        assert.equal(copied.get(`${kind} ${label}`), entry.id);
    }
    for (const unavailable of [false, true]) {
        await manualCopy(page, hasTouch, copied.get('model Sunset')!, unavailable);
        await page.reload();
    }
    step = 'inspect a ready control without evidence';
    await page.getByRole('link', { name: 'Evidence', exact: true }).click();
    await page.getByText('No evidence yet.').waitFor();
    await resetDuringIngestion(page, copied, hasTouch);
    await page.getByRole('link', { name: 'Experiment' }).click();
    step = 'reject deletion when evidence arrives during confirmation';
    const remove = page.getByRole('button', { name: 'Delete model Sunset' });
    await remove.click();
    const dialog = page.getByRole('dialog');
    await dialog.getByText(/permanently retire/).waitFor();
    const db = new DatabaseSync(database);
    try {
        db.exec('PRAGMA busy_timeout = 3000');
        db.prepare(`INSERT INTO combination_totals (control_id, model_id, condition_id, variant_id, acceptable_ms, to_acceptable, to_unacceptable)
            VALUES (?, ?, ?, ?, 9223372036854775807, 9223372036854775807, 9007199254740993)`).run(
            props.control.id,
            props.models[0].id,
            props.conditions[0].id,
            props.variants[0].id,
        );
    } finally {
        db.close();
    }
    const confirm = dialog.getByRole('button', { name: 'Confirm deletion' });
    await confirm.click();
    step = 'show the evidence alert in the open dialog';
    await dialog.getByRole('alert').filter({ hasText: 'Evidence prevents deletion' }).waitFor();
    const cancel = dialog.getByRole('button', { name: 'Cancel' });
    step = 'disable confirmation and allow cancellation';
    await cancel.click({ trial: true });
    assert(await confirm.isDisabled());
    await cancel.click();
    await dialog.waitFor({ state: 'hidden' });
    step = 'show one evidence notice per protected entry';
    await page
        .locator('dialog')
        .getByText(/Evidence prevents deletion/)
        .waitFor({ state: 'detached' });
    assert.equal(await page.getByText(/Evidence prevents deletion/).count(), 4);
    assert(await remove.isDisabled());
    await page.reload();
    await page.getByText('Ready', { exact: true }).waitFor();
    step = 'combine evidence filters and refresh independent changes';
    await page.getByRole('link', { name: 'Evidence', exact: true }).click();
    const filter = (name: string) => page.getByRole('combobox', { name, exact: true });
    const refresh = page.getByRole('button', { name: 'Refresh evidence' });
    const time = page.locator('time');
    step = 'read initial refresh time';
    const original = await time.getAttribute('datetime');
    assert(original);
    step = 'restore the evidence snapshot and refresh time from history';
    await page.getByRole('link', { name: 'Experiment' }).click();
    await page.getByText('Ready', { exact: true }).waitFor();
    await page.goBack();
    await page.getByText('9223372036854775807 ms', { exact: true }).waitFor();
    assert.equal(await time.getAttribute('datetime'), original);
    step = 'select evidence choices';
    await filter('Model').selectOption(props.models[0].id);
    await filter('Condition').selectOption(props.conditions[1].id);
    await filter('Evaluation variant').selectOption(props.variants[1].id);
    const previous = page.getByText('9223372036854775807 ms', { exact: true });
    const empty = page.getByText('No evidence matches these filters.');
    step = 'wait for filtered empty state';
    await empty.waitFor();
    step = 'insert independent evidence';
    const writer = new DatabaseSync(database);
    try {
        const ids = [props.control.id, props.models[0].id, props.conditions[1].id, props.variants[1].id];
        writer
            .prepare(
                'INSERT INTO combination_totals (control_id, model_id, condition_id, variant_id, acceptable_ms, unacceptable_ms, to_acceptable, to_unacceptable) VALUES (?, ?, ?, ?, 42, 0, 0, 0)',
            )
            .run(...ids);
        const rows = await downloadEvidence(page, hasTouch);
        assert.equal(rows.length, 5);
        assert(rows.some((row) => row.endsWith(',9223372036854775807,0,9223372036854775807,9007199254740993')));
        assert(rows.some((row) => row.endsWith(',42,0,0,0')));
        assert.equal(rows.filter((row) => row.endsWith(',0,0,0,0')).length, 2);
        await empty.waitFor();
        step = 'refresh after change';
        await refresh.click();
        step = 'find refreshed row';
        await page.getByText('42 ms', { exact: true }).waitFor();
        assert(await previous.isHidden());
        const success = await time.getAttribute('datetime');
        assert.notEqual(success, original);
        await page.route('**/evidence', (route) => route.abort(), { times: 1 });
        step = 'refresh after change';
        await refresh.click();
        step = 'find failed refresh alert';
        await page.getByRole('alert').filter({ hasText: 'Refresh failed' }).waitFor();
        assert.equal(await time.getAttribute('datetime'), success);
        writer
            .prepare(
                'DELETE FROM combination_totals WHERE control_id = ? AND model_id = ? AND condition_id = ? AND variant_id = ?',
            )
            .run(...ids);
        step = 'refresh after change';
        await refresh.click();
        step = 'wait for filtered empty state';
        await empty.waitFor();
        assert.equal(await filter('Model').inputValue(), ids[1]);
        assert.equal(await filter('Condition').inputValue(), ids[2]);
        assert.equal(await filter('Evaluation variant').inputValue(), ids[3]);
    } finally {
        writer.close();
    }
    step = 'clear selections';
    await page.getByRole('button', { name: 'Clear filters' }).click();
    await previous.waitFor();
    for (const label of ['Model', 'Condition', 'Evaluation variant'])
        assert.equal(await filter(label).inputValue(), '');
    step = 'select a condition before another operator deletes it';
    const condition = filter('Condition');
    const rainy = copied.get('condition Rainy')!;
    await condition.selectOption(rainy);
    await empty.waitFor();
    const other = await isolatedPage(page.context().browser()!, url, page.viewportSize(), hasTouch);
    await other.page.goto(detail);
    await other.page.getByRole('button', { name: 'Delete condition Rainy' }).click();
    await other.page.getByRole('button', { name: 'Confirm deletion' }).click();
    const editRainy = other.page.getByRole('button', { name: 'Edit condition Rainy' });
    await editRainy.waitFor({ state: 'hidden' });
    await other.page.getByRole('button', { name: 'Add condition' }).click();
    await other.page.getByLabel('Name', { exact: true }).fill('Rainy');
    await other.page.getByRole('button', { name: 'Save condition' }).click();
    await editRainy.waitFor();
    await other.close();
    step = 'retain the deleted condition after its name is reused';
    await refresh.click();
    await condition.locator(`option[value="${rainy}"]`).filter({ hasText: 'Rainy' }).waitFor({ state: 'detached' });
    assert.equal(await condition.inputValue(), rainy);
    assert.equal(await condition.locator('option:checked').textContent(), `Deleted condition (${rainy})`);
    const replacement = await condition
        .getByRole('option', { name: 'Active: Rainy', exact: true })
        .getAttribute('value');
    assert(replacement && replacement !== rainy);
    copied.set('condition Rainy', replacement);
    await empty.waitFor();
    assert(await previous.isHidden());
    await page.getByRole('button', { name: 'Clear filters' }).click();
    await previous.waitFor();
    assert.equal(await condition.inputValue(), '');
    assert.equal(await condition.getByRole('option', { name: /Deleted condition/ }).count(), 0);
    await page.getByRole('link', { name: 'Experiment' }).click();
    await page.getByText('Ready', { exact: true }).waitFor();
    assert.equal(await page.getByText(/Evidence prevents deletion/).count(), 4);
    await editMetadata(page, [
        ['control', 'Porch lighting', 'Porch lights'],
        ['condition', 'All', 'Any time'],
        ['evaluation variant', 'Default', 'Standard'],
        ['model', 'Sunset', 'Dusk'],
    ]);
    await page.reload();
    await page.getByRole('heading', { name: 'Porch lights' }).waitFor();
    await page.getByText('Dusk', { exact: true }).waitFor();
    await conflictingEdits(page, hasTouch, copied.get('model Sunset')!);
    step = 'preserve a conflicting draft';
    await page.getByRole('link', { name: 'Controls' }).click();
    const edited = page.getByRole('link', { name: /Porch lights/ });
    await edited.waitFor();
    assert.match(await edited.innerText(), /Has evidence/);
    assert.match(await edited.innerText(), /Ready[\s\S]*1 model[\s\S]*2 conditions[\s\S]*2 evaluation variants/i);
    await page.getByRole('button', { name: 'Create control' }).click();
    await name.fill('PORCH lights');
    await description.fill('Alternate schedule');
    await save.click();
    await page.getByRole('alert').filter({ hasText: 'already exists' }).waitFor();
    assert.equal(await name.inputValue(), 'PORCH lights');
    assert.equal(await description.inputValue(), 'Alternate schedule');
    assert(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth));
    await edited.click();
    await archiveExperiment(page, detail, hasTouch, copied, database);
    await deleteDefinition(page, hasTouch);
    await deleteControl(page, hasTouch);
    await retiredDrafts(page, hasTouch);
    await compareVariants(page, hasTouch);
    await rankingPopulation(page, url, hasTouch);
    if (hasTouch) await landscapeRankings(page, url);
}

async function assertFocusedButton(button: Locator) {
    assert(
        await button.evaluate((button) => {
            const { left, right, top, bottom } = button.getBoundingClientRect();
            return (
                button.matches(':focus-visible') &&
                [left + 5, right - 5].every((x) =>
                    [top + 5, bottom - 5].every((y) => button.contains(document.elementFromPoint(x, y))),
                )
            );
        }),
    );
}

async function landscapeRankings(page: Page, url: URL) {
    step = 'create a landscape report with long condition names';
    await page.setViewportSize({ width: 812, height: 375 });
    await page.goto(url.href);
    await create(page, 'control', 'Landscape report');
    for (let i = 0; i < 5; i++) await create(page, 'model', `Model ${i}`);
    const prefix = 'W'.repeat(99);
    for (let i = 0; i < 10; i++) await create(page, 'condition', prefix + i);
    await page.getByRole('link', { name: 'Rankings' }).click();
    const matrix = page.getByRole('region', { name: 'Rankings matrix' });
    const heading = matrix.getByRole('columnheader', { name: prefix + 0, exact: true });
    await heading.waitFor();
    step = 'reach Inspect below long sticky headings in landscape';
    await matrix.focus();
    const buttons = matrix.getByRole('button', { name: /Inspect/ });
    await page.keyboard.press('Tab');
    await assertFocusedButton(buttons.first());
    await page.keyboard.press('Tab');
    await assertFocusedButton(buttons.nth(1));
    await matrix.evaluate((element) => element.scrollTo(element.scrollWidth, element.scrollHeight));
    const last = matrix.getByRole('columnheader', { name: prefix + 9, exact: true });
    assert.equal((await last.boundingBox())?.y, (await matrix.boundingBox())?.y);
    assert.equal(await last.innerText(), prefix + 9);
    assert(
        await last.evaluate((element) => {
            const range = document.createRange();
            range.selectNodeContents(element);
            const text = range.getBoundingClientRect();
            const header = element.getBoundingClientRect();
            return text.width <= header.width && text.height <= header.height;
        }),
    );
    await page.keyboard.press('Shift+Tab');
    await assertFocusedButton(buttons.first());

    step = 'include an archived maximum-length condition in the compact matrix';
    await page.getByRole('link', { name: 'Experiment' }).click();
    const archive = page.getByRole('button', { name: `Archive condition ${prefix}9` });
    await archive.click();
    await archive.waitFor({ state: 'hidden' });
    await page.getByRole('link', { name: 'Rankings' }).click();
    const archivedName = `${prefix}9 (Archived)`;
    await page.getByRole('checkbox', { name: archivedName }).click();
    const archived = matrix.getByRole('columnheader', { name: archivedName, exact: true });
    await archived.waitFor();
    const count = await buttons.count();
    assert.equal(count, 55);
    for (const height of [220, 320]) {
        step = `tab through long condition names at 375×${height}`;
        await page.setViewportSize({ width: 375, height });
        await matrix.focus();
        for (let index = 0; index < count; index++) {
            await page.keyboard.press('Tab');
            await assertFocusedButton(buttons.nth(index));
        }
        await matrix.evaluate((element) => (element.scrollLeft = element.scrollWidth));
        assert.equal(await archived.innerText(), archivedName);
        assert(
            await archived.evaluate((element) => {
                const range = document.createRange();
                range.selectNodeContents(element);
                const text = range.getBoundingClientRect();
                const corner = element.parentElement!.firstElementChild!.getBoundingClientRect();
                return text.left >= corner.right && text.top >= corner.top && text.bottom <= corner.bottom;
            }),
        );
        assert.equal((await archived.boundingBox())?.y, (await matrix.boundingBox())?.y);
        await matrix.evaluate((element) => element.scrollTo(0, 0));
        await page.keyboard.press('Shift+Tab');
        await assertFocusedButton(buttons.nth(-2));
    }
}

async function rankingPopulation(page: Page, url: URL, hasTouch: boolean) {
    step = 'link missing ranking definitions to Experiment';
    await page.goto(url.href);
    const button = (name: string) => page.getByRole('button', { name, exact: true });
    const link = (name: string) => page.getByRole('link', { name, exact: true });
    const name = page.getByLabel('Name', { exact: true });
    await button('Create control').click();
    await name.fill('Weekend report');
    await button('Save control').click();
    await link('Rankings').click();
    await page.getByText('No models defined.').waitFor();
    await page.getByText('Add missing definitions in').getByRole('link', { name: 'Experiment' }).click();
    for (const [kind, label] of [
        ['model', 'Timer'],
        ['condition', 'Weekend'],
    ]) {
        await button(`Add ${kind}`).click();
        await name.fill(label);
        await button(`Save ${kind}`).click();
        await button(`Archive ${kind} ${label}`).waitFor();
    }
    const control_id = await copyId(page, 'control Weekend report', hasTouch);
    const model_id = await copyId(page, 'model Timer', hasTouch);
    const variant_id = await copyId(page, 'evaluation variant Default', hasTouch);
    for (const [condition, acceptable_ms] of [
        ['All', 9],
        ['Weekend', 1],
    ] as const) {
        const condition_id = await copyId(page, `condition ${condition}`, hasTouch);
        await submitEvidence(page, {
            control_id,
            model_id,
            condition_id,
            variant_id,
            acceptable_ms,
            unacceptable_ms: 1,
            to_acceptable: 1,
            to_unacceptable: 1,
        });
    }
    step = 'rerank Weekend alone and restore active defaults';
    await link('Rankings').click();
    const weekend = (rank: number) => page.getByRole('cell', { name: new RegExp(`50.00%.*Rank ${rank}`) });
    await weekend(2).waitFor();
    assert.deepEqual(await backgrounds(weekend(2).getByText(/^Rank /)), ['rgb(255, 164, 102)']);
    const conditions = page.getByRole('group', { name: 'Conditions' });
    const all = conditions.getByRole('checkbox', { name: 'All', exact: true });
    if (hasTouch) await all.tap();
    else await all.press('Space');
    await weekend(1).waitFor();
    assert.deepEqual(await backgrounds(weekend(1).getByText(/^Rank /)), ['rgb(255, 224, 102)']);
    await page.getByText(/Custom population.*1 of 1 pairs eligible/).waitFor();
    await conditions.getByRole('button', { name: 'Clear' }).click();
    await page.getByText('Choose at least one condition.').waitFor();
    assert.equal(await page.getByRole('table').count(), 0);
    await conditions.getByRole('button', { name: 'Select all' }).click();
    await weekend(2).waitFor();
    assert.deepEqual(await backgrounds(weekend(2).getByText(/^Rank /)), ['rgb(255, 164, 102)']);
    await navigateControl(page, hasTouch, 'Experiment');
    step = 'include archived-only definitions on a retired control';
    for (const target of ['model Timer', 'condition Weekend', 'evaluation variant Default', 'control']) {
        const archive = button(`Archive ${target}`);
        await archive.click();
        await archive.waitFor({ state: 'hidden' });
    }
    await link('Rankings').click();
    await page.getByText('Weekend report (Archived)').waitFor();
    await page.getByText(/No active models/).waitFor();
    await page.getByText(/No active evaluation variant/).waitFor();
    await page.getByRole('combobox').selectOption({ label: 'Default (Archived)' });
    await page.waitForURL(/variant=/);
    await page.getByRole('checkbox', { name: 'Timer (Archived)' }).click();
    await page.getByRole('rowheader', { name: 'Timer (Archived)' }).waitFor();
    await page.getByRole('checkbox', { name: 'Weekend (Archived)' }).click();
    await page.getByRole('columnheader', { name: 'Weekend (Archived)' }).waitFor();
    await weekend(2).waitFor();
    assert.deepEqual(await backgrounds(weekend(2).getByText(/^Rank /)), ['rgb(255, 164, 102)']);
    step = 'inspect archived choices in the custom rankings list';
    await button('List').click();
    const archived = page.getByRole('listitem').filter({ hasText: 'Weekend (Archived)' });
    assert.match(await archived.innerText(), /Timer \(Archived\).*50\.00%.*Rank 2/s);
    await button('Inspect Timer (Archived) / Weekend (Archived)').click();
    await page.getByRole('dialog').getByText('Rank 2 of 2').waitFor();
    await button('Close').click();
    await button('Restore defaults').click();
    await page.waitForURL(/\/rankings$/);
    assert.equal(await page.getByRole('table').count(), 0);
    assert.equal(await page.getByRole('list', { name: 'Rankings' }).count(), 0);
    assert.equal(await page.getByRole('combobox').inputValue(), '');
    assert(!(await page.getByRole('checkbox', { name: 'Timer (Archived)' }).isChecked()));
}

async function create(target: Page, kind: string, name: string) {
    const button = (label: string) => target.getByRole('button', { name: label, exact: true });
    await button(kind === 'control' ? 'Create control' : `Add ${kind}`).click();
    await target.getByLabel('Name', { exact: true }).fill(name);
    await button(`Save ${kind}`).click();
    await button(`Edit ${kind} ${name}`).waitFor();
}

async function compareVariants(page: Page, hasTouch: boolean) {
    step = 'open Compare with a single variant';
    const compare = page.getByRole('link', { name: 'Compare', exact: true });
    await compare.click();
    await page.getByText(/Add or reactivate/).waitFor();
    await navigateControl(page, hasTouch, 'Experiment');
    await create(page, 'evaluation variant', 'Strict');
    await compare.click();
    await page.getByText(/No pairs are rankable/).waitFor();
    await navigateControl(page, hasTouch, 'Experiment');
    step = 'prepare shared pairs with a missing leader and a tie';
    for (const model of ['Absent', 'Fixed', 'Light', 'Sunset', 'Timer', 'Void']) await create(page, 'model', model);
    await page.reload();
    const { props } = JSON.parse(await page.locator('script[type="application/json"]').innerText());
    async function seedVariant(variantId: string, scores: number[]) {
        for (const [i, score] of scores.entries()) {
            if (!score) continue;
            await submitEvidence(page, {
                control_id: props.control.id,
                model_id: props.models[i].id,
                condition_id: props.conditions[0].id,
                variant_id: variantId,
                acceptable_ms: score,
                unacceptable_ms: 100 - score,
                to_acceptable: 1,
                to_unacceptable: 1,
            });
        }
    }
    await seedVariant(props.variants[0].id, [90, 60, 50, 50, 40, 100]);
    await seedVariant(props.variants[1].id, [0, 70, 80, 80, 40]);
    step = 'verify shared ranks and distinct choices';
    await compare.click();
    const baseline = page.getByRole('combobox', { name: 'Baseline' });
    const alternative = page.getByRole('combobox', { name: 'Alternative' });
    assert.equal(await baseline.inputValue(), props.variants[0].id);
    assert.equal(await alternative.inputValue(), props.variants[1].id);
    assert(await alternative.locator('option', { hasText: 'Default' }).isDisabled());
    assert(await baseline.locator('option', { hasText: 'Strict' }).isDisabled());
    step = 'default to slope chart';
    const slopes = page.getByRole('figure', { name: 'Shared ranks' });
    const table = page.getByRole('button', { name: 'Table', exact: true });
    assert(await slopes.isVisible());
    await table.click();
    await page.waitForURL(/view=table/);
    await page.reload();
    await page.getByRole('table').waitFor();
    const rows = page.locator('tbody tr');
    assert.equal(await rows.count(), 4);
    await page.getByRole('row', { name: /Fixed All 60.00% .* 1 70.00% .* 3 [+]10.00 pp Fall 2 places/ }).waitFor();
    for (const model of ['Light', 'Sunset'])
        await page.getByRole('row', { name: new RegExp(model + ' All 50.00% .* 2 80.00% .* 1') }).waitFor();
    await page.getByRole('row', { name: /Timer.*Unchanged/ }).waitFor();
    step = 'read how ties affect rank colors in each variant';
    const legend = page
        .getByRole('paragraph')
        .filter({ hasText: /Each variant colors the same shared pairs independently/i });
    assert(await legend.isVisible());
    assert.match(await legend.innerText(), /midpoint of the places they share.*same rank can have different colors/i);
    step = 'color each shared rank by its own tie group';
    const fixedRanks = rows.filter({ hasText: 'Fixed' }).getByText(/^[13]$/);
    const firstColor = 'rgb(117, 224, 102)';
    const thirdColor = 'rgb(255, 194, 102)';
    const tiedFirst = 'rgb(163, 224, 102)';
    const middle = 'rgb(255, 224, 102)';
    assert.deepEqual(await backgrounds(fixedRanks), [firstColor, thirdColor]);
    const tiedRanks = rows.filter({ hasText: /Light|Sunset/ }).getByText(/^[12]$/);
    assert.deepEqual(await backgrounds(tiedRanks), [middle, tiedFirst, middle, tiedFirst]);
    step = 'read black movement arrows and their accessible names';
    async function movement(scope: Locator, name: string, arrow: string) {
        const indicator = scope.getByRole('img', { name, exact: true });
        assert.equal(await indicator.innerText(), arrow);
        assert.equal(await indicator.evaluate((node) => getComputedStyle(node).color), 'rgb(0, 0, 0)');
    }
    await movement(rows.filter({ hasText: 'Fixed' }), 'Fall 2 places', '↓ 2');
    await movement(rows.filter({ hasText: 'Light' }), 'Climb 1 place', '↑ 1');
    await movement(rows.filter({ hasText: 'Timer' }), 'Unchanged 0 places', '→ 0');
    step = 'summarize movements over shared pairs';
    const summary = page.getByRole('region', { name: 'Rank movement' });
    await summary.getByText('↑ 2 · ↓ 1 · → 1').waitFor();
    await movement(summary, '2 climbs', '↑ 2');
    await movement(summary, '1 fall', '↓ 1');
    await movement(summary, '1 unchanged', '→ 1');
    await movement(summary, 'climb', '↑');
    await movement(summary, 'fall', '↓');
    const extremes = summary.getByRole('definition');
    assert.deepEqual(await extremes.allInnerTexts(), ['1 place\nLight · All\nSunset · All', '2 places\nFixed · All']);
    step = 'account for excluded pairs and explain each variant';
    await page.getByText('6 selected · 4 compared · 2 excluded').waitFor();
    const disclosure = page.locator('summary').filter({ hasText: 'Excluded pairs' });
    if (hasTouch) await disclosure.tap();
    else await disclosure.press('Enter');
    const excluded = page.getByRole('list', { name: 'Excluded pairs' });
    assert.equal(await excluded.getByRole('listitem').count(), 2);
    const absent = excluded.getByRole('listitem').filter({ hasText: 'Absent' });
    assert.match(await absent.innerText(), /Baseline.*Default.*90.00%.*Alternative.*Strict.*No evidence/s);
    assert.match(
        await excluded.getByRole('listitem').filter({ hasText: 'Void' }).innerText(),
        /Insufficient evidence.*No unacceptable time.*No evidence/s,
    );
    step = 'inspect shared ranks and unranked evidence on both sides';
    for (const [label, rank, evidence] of [
        ['Fixed · All · Baseline · Default', 'Rank 1 of 4', '60 ms'],
        ['Fixed · All · Alternative · Strict', 'Rank 3 of 4', '70 ms'],
        ['Absent · All · Baseline · Default', 'Unranked', '90 ms'],
        ['Absent · All · Alternative · Strict', 'Unranked', 'No evidence'],
    ]) {
        const inspect = page.getByRole('button', { name: `Inspect ${label}`, exact: true });
        if (hasTouch) await inspect.tap();
        else await inspect.press('Enter');
        const dialog = page.getByRole('dialog', { name: label });
        await dialog.getByText(rank, { exact: true }).waitFor();
        await dialog.getByText(evidence).first().waitFor();
        if (hasTouch) await dialog.getByRole('button', { name: 'Close' }).tap();
        else await page.keyboard.press('Escape');
        await dialog.waitFor({ state: 'hidden' });
    }
    step = 'sort shared results and swap variants';
    const sort = page.getByRole('button', { name: 'Alternative rank' });
    if (hasTouch) await sort.tap();
    else await sort.press('Enter');
    await rows.first().filter({ hasText: 'Light' }).waitFor();
    assert.deepEqual(await backgrounds(fixedRanks), [firstColor, thirdColor]);
    step = 'trace independently ranked endpoints';
    const chart = page.getByRole('button', { name: 'Slope chart', exact: true });
    if (hasTouch) await chart.tap();
    else await chart.press('Enter');
    await slopes.waitFor();
    await summary.getByText('↑ 2 · ↓ 1 · → 1').waitFor();
    assert(await rows.first().isHidden());
    assert.equal(await slopes.getByRole('button').count(), 8);
    assert(await slopes.getByText('Absent').isHidden());
    const left = slopes.getByRole('group', { name: /^Baseline/ });
    const right = slopes.getByRole('group', { name: /^Alternative/ });
    const lastColor = 'rgb(255, 134, 102)';
    const endpointColors = (side: Locator) => backgrounds(side.getByText(/^\d+( tied)?$/));
    assert.deepEqual(await endpointColors(left), [firstColor, middle, middle, lastColor]);
    assert.deepEqual(await endpointColors(right), [tiedFirst, tiedFirst, thirdColor, lastColor]);
    assert.equal(await left.getByRole('img').count(), 0);
    await movement(right, 'Fall 2 places', '↓ 2');
    await movement(right, 'Unchanged 0 places', '→ 0');
    const baselineResults = [
        'Fixed All 60.00% 1',
        'Light All 50.00% 2 tied',
        'Sunset All 50.00% 2 tied',
        'Timer All 40.00% 4',
    ];
    const alternativeResults = [
        'Light All 80.00% 1 tied',
        'Sunset All 80.00% 1 tied',
        'Fixed All 70.00% 3',
        'Timer All 40.00% 4',
    ];
    async function connections(from: string[], to: string[]) {
        await slopes.waitFor();
        const endpoints = (side: Locator, edge: 'right' | 'left') =>
            side.getByRole('button').evaluateAll(
                (buttons, edge) =>
                    buttons
                        .map((button) => {
                            const rect = button.getBoundingClientRect();
                            return {
                                x: rect[edge],
                                y: rect.top + rect.height / 2,
                                text: (button as HTMLElement).innerText.replace(/\s+/g, ' '),
                            };
                        })
                        .sort((a, b) => a.y - b.y),
                edge,
            );
        const baseline = await endpoints(left, 'right');
        const alternative = await endpoints(right, 'left');
        const lines = await slopes.evaluate((figure) => {
            return Array.from(figure.querySelectorAll('line'), (line) => {
                const position = (x: SVGAnimatedLength, y: SVGAnimatedLength) => {
                    const point = new DOMPoint(x.baseVal.value, y.baseVal.value).matrixTransform(line.getScreenCTM()!);
                    return { x: point.x, y: point.y };
                };
                const style = getComputedStyle(line);
                return {
                    start: position(line.x1, line.y1),
                    end: position(line.x2, line.y2),
                    stroke: style.stroke,
                    dash: style.strokeDasharray,
                };
            }).sort((a, b) => a.start.y - b.start.y);
        });
        assert.deepEqual(
            baseline.map((p) => p.text),
            from,
        );
        assert.deepEqual(
            alternative.map((p) => p.text.replace(/ [↑↓→] \d+/, '')),
            to,
        );
        assert.equal(lines.length, from.length);
        for (const [index, line] of lines.entries()) {
            const start = baseline[index];
            const pair = start.text.split(/ \d+\.\d+%/)[0];
            const end = alternative.find((p) => p.text.startsWith(pair + ' '))!;
            assert(line.start.x < line.end.x);
            assert(Math.hypot(line.start.x - start.x, line.start.y - start.y) < 1);
            assert(Math.hypot(line.end.x - end.x, line.end.y - end.y) < 1);
            assert.equal(line.stroke, 'rgb(0, 0, 0)');
            assert.equal(line.dash, 'none');
        }
    }
    await connections(baselineResults, alternativeResults);
    const fixedLeft = left.getByRole('button', { name: /^Fixed All/ });
    const fixedRight = right.getByRole('button', { name: /^Fixed All/ });
    const endpoints = slopes.getByRole('button');
    const normal = await backgrounds(endpoints);
    const lineStyles = () =>
        slopes.locator('line').evaluateAll((lines) =>
            lines.map((line) => {
                const style = getComputedStyle(line);
                return { width: parseFloat(style.strokeWidth), opacity: Number(style.opacity) };
            }),
        );
    const ordinary = await lineStyles();
    async function trace(model?: string, pinned = false) {
        const colors = await backgrounds(endpoints);
        const names = await endpoints.allInnerTexts();
        const lines = await lineStyles();
        for (const [i, name] of names.entries()) {
            const active = model !== undefined && name.startsWith(model + '\n');
            assert.equal(colors[i] !== normal[i], active);
            if (i < lines.length) {
                assert.equal(lines[i].width > ordinary[i].width, active);
                assert.equal(lines[i].opacity < 1, !!model && !active);
            }
        }
        assert.equal(await slopes.getByRole('button', { pressed: true }).count(), pinned ? 2 : 0);
    }
    step = 'temporarily trace a crossing from either column';
    for (const endpoint of [fixedLeft, fixedRight]) {
        if (!hasTouch) {
            await endpoint.hover();
            await trace('Fixed');
            await page.mouse.move(0, 0);
            await trace();
        }
        await endpoint.focus();
        await trace('Fixed');
        await chart.focus();
        await trace();
    }
    if (!hasTouch) {
        step = 'follow keyboard focus with the pointer resting on another pair';
        await fixedLeft.hover();
        await fixedLeft.press('Tab');
        await trace('Light');
        await page.mouse.move(0, 0);
        await trace('Light');
        await chart.focus();
        await trace();
    }
    step = 'hold a trace after leaving the pair and switch sides';
    if (hasTouch) await fixedRight.tap();
    else await fixedRight.click();
    await page.mouse.move(0, 0);
    await chart.focus();
    await trace('Fixed', true);
    const light = left.getByRole('button', { name: /^Light All/ });
    if (hasTouch) await light.tap();
    else await light.press('Enter');
    await fixedRight.focus();
    await trace('Light', true);
    step = 'dismiss a trace after focus leaves or by tapping its other end';
    if (hasTouch) await right.getByRole('button', { name: /^Light All/ }).tap();
    else await page.keyboard.press('Escape');
    await trace();
    await fixedLeft.press('Space');
    await trace('Fixed', true);
    await fixedLeft.press('Space');
    await trace();
    assert(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth));
    await table.click();
    await rows.first().filter({ hasText: 'Light' }).waitFor();
    await chart.click();
    await slopes.waitFor();
    const viewport = page.viewportSize()!;
    const editor = await isolatedPage(page.context().browser()!, new URL(page.url()), viewport, hasTouch);
    await editor.page.goto(new URL('/controls/' + props.control.id, page.url()).href);
    const longModel = 'Fixed' + 'W'.repeat(95);
    const longCondition = 'All' + 'W'.repeat(97);
    await editMetadata(editor.page, [
        ['model', 'Fixed', longModel],
        ['condition', 'All', longCondition],
    ]);
    step = 'refresh crossing lines with wrapped model and condition names';
    await refreshReport(page, hasTouch);
    const renamed = (values: string[]) =>
        values.map((value) => value.replace('Fixed', longModel).replace('All', longCondition));
    await connections(renamed(baselineResults), renamed(alternativeResults));
    step = 'scroll the chart without widening the page after resizing';
    await page.setViewportSize({ width: 280, height: viewport.height });
    assert(
        await slopes.evaluate((figure) => {
            const scroll = [figure, ...figure.querySelectorAll('*')].find(
                (node) => getComputedStyle(node).overflowX === 'auto' && node.scrollWidth > node.clientWidth,
            );
            if (!scroll) return false;
            scroll.scrollLeft = scroll.scrollWidth;
            return scroll.scrollLeft > 0 && document.documentElement.scrollWidth <= window.innerWidth;
        }),
    );
    await connections(renamed(baselineResults), renamed(alternativeResults));
    await page.setViewportSize(viewport);
    await connections(renamed(baselineResults), renamed(alternativeResults));
    await editMetadata(editor.page, [
        ['model', longModel, 'Fixed'],
        ['condition', longCondition, 'All'],
    ]);
    await editor.close();
    step = 'reverse chart slopes with Swap';
    const swap = page.getByRole('button', { name: 'Swap' });
    if (hasTouch) await swap.tap();
    else await swap.press('Enter');
    step = 'read swapped slopes';
    await right.getByRole('button', { name: /Fixed All 60.00% 1 Climb/ }).waitFor();
    await connections(alternativeResults, baselineResults);
    await summary.getByText('↑ 1 · ↓ 2 · → 1').waitFor();
    await table.click();
    step = 'read swapped table';
    await page.getByRole('row', { name: /Fixed All 70.00% .* 3 60.00% .* 1 -10.00 pp Climb 2 places/ }).waitFor();
    assert.equal(await rows.count(), 4);
    await movement(rows.filter({ hasText: 'Fixed' }), 'Climb 2 places', '↑ 2');
    assert.deepEqual(await backgrounds(fixedRanks), [thirdColor, firstColor]);
    assert.deepEqual(await extremes.allInnerTexts(), ['2 places\nFixed · All', '1 place\nLight · All\nSunset · All']);
    await disclosure.click();
    assert.match(await absent.innerText(), /Baseline.*Strict.*No evidence.*Alternative.*Default.*90.00%/s);
    step = 'choose an archived alternative explicitly';
    await page.getByRole('link', { name: 'Experiment' }).click();
    await page.getByRole('button', { name: 'Archive evaluation variant Strict' }).click();
    await page.getByRole('checkbox', { name: 'Show archived evaluation variants (1)' }).waitFor();
    await compare.click();
    step = 'keep the missing alternative empty while changing baseline';
    const held = await holdReport(page, '**/compare?*', () => baseline.selectOption({ label: 'Strict (Archived)' }));
    await page.getByText('Loading comparison…').waitFor();
    assert.equal(await alternative.inputValue(), '');
    assert(await swap.isDisabled());
    await held.continue();
    await page.waitForURL(/alternative=none/);
    step = 'explain a missing baseline without assigning a default';
    await page.goto(new URL('?baseline=' + crypto.randomUUID(), page.url()).href);
    await page.getByRole('alert').filter({ hasText: 'The selected baseline is unavailable' }).waitFor();
    assert.equal(await baseline.inputValue(), '');
    step = 'keep the missing baseline empty while changing alternative';
    await page.goto(new URL('?baseline=none', page.url()).href);
    assert.equal(await page.getByRole('alert').count(), 0);
    const missingBaseline = await holdReport(page, '**/compare?*', () =>
        alternative.selectOption({ label: 'Strict (Archived)' }),
    );
    await page.getByText('Loading comparison…').waitFor();
    assert.equal(await baseline.inputValue(), '');
    assert(await swap.isDisabled());
    await missingBaseline.continue();
    await page.waitForURL(/alternative=/);
    step = 'restore the only active baseline while Compare defaults load';
    const restoring = await holdReport(page, '**/compare', () =>
        page.getByRole('button', { name: 'Restore defaults' }).click(),
    );
    await page.getByText('Loading comparison…').waitFor();
    assert.equal(await baseline.inputValue(), props.variants[0].id);
    assert(await swap.isDisabled());
    await restoring.continue();
    await page.waitForURL('**/compare');
    assert.equal(await alternative.inputValue(), '');
    await alternative.selectOption({ label: 'Strict (Archived)' });
    await table.click();
    await page.getByRole('row', { name: /Fixed.*Fall 2 places/ }).waitFor();
    assert(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth));
    step = 'change both variants before the first comparison returns';
    await page.getByRole('link', { name: 'Experiment' }).click();
    await create(page, 'evaluation variant', 'Wide');
    await create(page, 'evaluation variant', 'Zero');
    await compare.click();
    await alternative.selectOption({ label: 'Strict (Archived)' });
    await table.click();
    const original = page.getByRole('row', { name: /Fixed.*Fall 2 places/ });
    await original.waitFor();
    const network = await page.context().newCDPSession(page);
    await network.send('Network.emulateNetworkConditions', {
        offline: false,
        latency: 750,
        downloadThroughput: -1,
        uploadThroughput: -1,
    });
    await chart.click();
    await slopes.waitFor();
    assert(await slopes.getByText('Alternative · Strict (Archived)').isVisible());
    step = 'combine rapid changes to both comparison filters';
    const filters = page.getByRole('group', { name: 'Models', exact: true });
    await filters.getByLabel('Light').uncheck();
    await filters.getByLabel('Sunset').uncheck();
    await page.getByText('4 selected · 2 compared · 2 excluded').waitFor();
    for (const side of [left, right]) assert.deepEqual(await endpointColors(side), [tiedFirst, 'rgb(255, 164, 102)']);
    await connections(['Fixed All 60.00% 1', 'Timer All 40.00% 2'], ['Fixed All 70.00% 1', 'Timer All 40.00% 2']);
    await page.goBack();
    await page.getByText('6 selected · 4 compared · 2 excluded').waitFor();
    await slopes.waitFor();
    step = 'keep a pending baseline while selecting an alternative';
    const first = page.waitForRequest('**/compare?*');
    const [wide] = await baseline.selectOption({ label: 'Wide' });
    await first;
    assert(await original.isHidden());
    assert(await summary.isHidden());
    assert(await slopes.isHidden());
    assert(await alternative.locator('option', { hasText: 'Wide' }).isDisabled());
    const [zero] = await alternative.selectOption({ label: 'Zero' });
    await page.getByText(/No pairs are rankable/).waitFor();
    assert(await chart.isHidden());
    assert(await summary.isHidden());
    step = 'retain the newly selected baseline after changing alternative';
    assert.equal(await baseline.inputValue(), wide);
    assert.equal(await alternative.inputValue(), zero);

    step = 'restore the previous comparison and swap a pending choice';
    await page.goBack();
    await slopes.waitFor();
    await table.click();
    await original.waitFor();
    await alternative.selectOption({ label: 'Zero' });
    if (hasTouch) await swap.tap();
    else await swap.press('Enter');
    await page.getByText(/No pairs are rankable/).waitFor();
    await network.detach();
    assert.equal(await baseline.inputValue(), zero);
    assert.equal(await alternative.inputValue(), props.variants[0].id);

    await page.getByText('6 selected · 0 compared · 6 excluded').waitFor();
    await excluded.waitFor();
    assert.equal(await excluded.getByRole('listitem').count(), 6);
    assert.match(await absent.innerText(), /Baseline.*Zero.*No evidence.*Alternative.*Default.*90.00%/s);
    step = 'restore settled choices after a failed comparison';
    await page.route('**/compare?*', (route) => route.abort(), { times: 1 });
    await baseline.selectOption({ label: 'Wide' });
    await page.getByRole('alert').filter({ hasText: 'Could not load the comparison' }).waitFor();
    assert.equal(await baseline.inputValue(), zero);
    assert.equal(await alternative.inputValue(), props.variants[0].id);

    step = 'compare tied leaders with one member replaced';
    await seedVariant(wide, [0, 80, 80, 70, 40]);
    await seedVariant(zero, [0, 75, 75, 60, 30]);
    await alternative.selectOption({ label: 'Strict (Archived)' });
    await summary.getByText('Rank-one pairs changed.').waitFor();
    await summary.getByText('↑ 1 · ↓ 1 · → 2').waitFor();
    step = 'trace tied leaders with unchanged rank across different rows';
    await chart.click();
    await connections(
        ['Fixed All 75.00% 1 tied', 'Light All 75.00% 1 tied', 'Sunset All 60.00% 3', 'Timer All 30.00% 4'],
        alternativeResults,
    );
    await right.getByRole('button', { name: /Light All 80.00% 1 tied Unchanged 0 places/ }).waitFor();
    step = 'compare identical ranks with different scores';
    await alternative.selectOption({ label: 'Wide' });
    await summary.getByText('Rank-one pairs stayed the same.').waitFor();
    await summary.getByText('↑ 0 · ↓ 0 · → 4').waitFor();
    assert.deepEqual(await extremes.allInnerTexts(), ['None', 'None']);

    step = 'flag one-direction estimates only on the affected endpoints';
    for (const [index, recoveries] of [
        [0, 1],
        [5, 0],
    ]) {
        await submitEvidence(page, {
            control_id: props.control.id,
            model_id: props.models[index].id,
            condition_id: props.conditions[0].id,
            variant_id: wide,
            acceptable_ms: 50,
            unacceptable_ms: 50,
            to_acceptable: recoveries,
            to_unacceptable: 1 - recoveries,
        });
    }
    await seedVariant(zero, [60, 0, 0, 0, 0, 40]);
    const extremesChart = new URL(page.url());
    extremesChart.searchParams.set('models', [props.models[0].id, props.models[5].id].join(','));
    await page.goto(extremesChart.href);
    const unflagged = ['Absent All 60.00% 1', 'Void All 40.00% 2'];
    const flagged = ['Absent All 100.00% 1 One-direction estimate', 'Void All 0.00% 2 One-direction estimate'];
    await connections(unflagged, flagged);
    step = 'keep one-direction estimates flagged after Swap';
    await swap.click();
    await left.getByRole('button', { name: /Absent All 100.00%/ }).waitFor();
    await connections(flagged, unflagged);

    step = 'carry an archived baseline and an empty model selection into Compare';
    await navigateControl(page, hasTouch, 'Rankings');
    step = 'choose Strict from Rankings';
    await page.getByRole('combobox', { name: 'Evaluation variant' }).selectOption({ label: 'Strict (Archived)' });
    step = 'persist Strict as the Rankings variant';
    await page.waitForURL(/variant=/);
    step = 'carry the default baseline into Compare while Rankings defaults load';
    const reset = await holdReport(page, '**/rankings', () =>
        page.getByRole('button', { name: 'Restore defaults' }).click(),
    );
    assert.equal(await page.getByRole('combobox', { name: 'Evaluation variant' }).inputValue(), props.variants[0].id);
    await navigateControl(page, hasTouch, 'Compare');
    await reset.continue();
    assert.equal(await baseline.inputValue(), props.variants[0].id);
    assert.equal(await alternative.inputValue(), wide);
    await page.goBack();
    await page.waitForURL(/variant=/);
    step = 'clear Rankings models';
    const models = page.getByRole('group', { name: 'Models', exact: true });
    await models.getByRole('button', { name: 'Clear' }).click();
    await page.waitForURL(/models=none/);
    step = 'follow Compare with no models';
    assert.equal(await compare.count(), 1);
    await navigateControl(page, hasTouch, 'Compare');
    step = 'restore the archived baseline and empty models from Rankings';
    await page.getByText('Choose at least one model.').waitFor();
    assert.equal(await baseline.inputValue(), props.variants[1].id);
    assert.equal(await alternative.inputValue(), props.variants[0].id);
    step = 'select Fixed directly in Compare';
    await models.getByLabel('Fixed').check();
    await page.getByText('1 selected · 1 compared · 0 excluded').waitFor();
    step = 'select all conditions directly in Compare';
    await page.getByRole('group', { name: 'Conditions' }).getByRole('button', { name: 'Select all' }).click();
    await page.waitForURL(/conditions=/);
    await page.getByText('1 selected · 1 compared · 0 excluded').waitFor();
    await table.click();
    step = 'sort the single shared pair';
    await page.getByRole('row', { name: /Fixed.*Unchanged/ }).waitFor();
    await sort.click();
    await page.locator('th[aria-sort="ascending"]').filter({ hasText: 'Alternative rank' }).waitFor();
    await chart.click();
    await slopes.waitFor();
    step = 'navigate comparison presentation history';
    const bookmark = page.url();
    assert(!/Fixed|Strict|Default/.test(bookmark));
    await page.goBack();
    await page.locator('th[aria-sort="ascending"]').filter({ hasText: 'Alternative rank' }).waitFor();
    await page.goForward();
    await slopes.waitFor();
    step = 'reopen the chart with current evidence';
    await seedVariant(props.variants[0].id, [0, 20]);
    await table.click();
    await page.getByRole('row', { name: /Fixed.*60.00%/ }).waitFor();
    step = 'refresh the sorted comparison and retain the current view';
    await refreshReport(page, hasTouch);
    await page.getByRole('row', { name: /Fixed.*40.00%/ }).waitFor();
    await page.locator('th[aria-sort="ascending"]').filter({ hasText: 'Alternative rank' }).waitFor();
    await page.goto(bookmark);
    await slopes.waitFor();
    await table.click();
    await page.getByRole('row', { name: /Fixed.*40.00%/ }).waitFor();

    const peer = await isolatedPage(page.context().browser()!, new URL(page.url()), page.viewportSize(), hasTouch);
    const other = peer.page;
    await other.goto(new URL('/controls/' + props.control.id, page.url()).href);
    await editMetadata(other, [['model', 'Fixed', 'Corrected']]);
    step = 'follow renamed and archived selections only on refresh';
    await create(other, 'model', 'Temporary');
    for (const target of ['model Corrected', 'condition All']) {
        const archive = other.getByRole('button', { name: 'Archive ' + target, exact: true });
        await archive.click();
        await archive.waitFor({ state: 'hidden' });
    }
    await page.getByRole('row', { name: /Fixed.*40.00%/ }).waitFor();
    await refreshReport(page, hasTouch);
    await page.getByRole('row', { name: /Corrected \(Archived\).*All \(Archived\).*40.00%/ }).waitFor();
    await page.goto(bookmark);
    await left.getByText('Corrected (Archived)').waitFor();
    await right.getByRole('button', { name: /Corrected \(Archived\) All \(Archived\)/ }).waitFor();
    await table.click();
    await page.getByRole('row', { name: /Corrected.*40.00%/ }).waitFor();
    const sortedTable = page.url();
    await page.goBack();
    await slopes.waitFor();
    await navigateControl(other, hasTouch, 'Evidence');
    step = 'refresh chart, summary and exclusions after a reset';
    const resetDefault = other.getByRole('button', { name: 'Reset Corrected / All / Default' });
    await resetDefault.click();
    await other.getByRole('button', { name: 'Confirm reset' }).click();
    await resetDefault.waitFor({ state: 'hidden' });
    assert(await slopes.isVisible());
    await refreshReport(page, hasTouch);
    await page.getByText('1 selected · 0 compared · 1 excluded').waitFor();
    assert(await slopes.isHidden());
    assert(await summary.isHidden());
    await excluded
        .getByText(/No evidence/)
        .first()
        .waitFor();

    step = 'reopen the sorted Compare table after reset through Forward';
    await page.goForward();
    await page.waitForURL(sortedTable);
    await page.getByText('1 selected · 0 compared · 1 excluded').waitFor();
    assert(await summary.isHidden());

    await navigateControl(other, hasTouch, 'Experiment');
    step = 'leave a deleted selection empty despite a same-name replacement';
    await models.getByRole('button', { name: 'Clear' }).click();
    await page.getByText('Choose at least one model.').waitFor();
    await models.getByLabel('Temporary').check();
    await page.getByText('1 selected · 0 compared · 1 excluded').waitFor();
    const stale = page.url();
    await other.getByRole('button', { name: 'Delete model Temporary' }).click();
    await other.getByRole('button', { name: 'Confirm deletion' }).click();
    await other.getByRole('button', { name: 'Edit model Temporary' }).waitFor({ state: 'hidden' });
    await create(other, 'model', 'Temporary');
    await peer.close();
    step = 'reconcile the deleted model on refresh and bookmark reopening';
    await refreshReport(page, hasTouch);
    await page.getByText(/Selected models unavailable: 1/).waitFor();
    await page.goto(stale);
    await page.getByText(/Selected models unavailable: 1/).waitFor();
    await page.getByText('Choose at least one model.').waitFor();
    assert(!(await models.getByLabel('Temporary').isChecked()));
}

async function retiredDrafts(page: Page, hasTouch: boolean) {
    const button = (target: Page, name: string) => target.getByRole('button', { name, exact: true });
    step = 'create a disposable experiment for concurrent deletion';
    await create(page, 'control', 'Gate');
    const { page: other, close } = await isolatedPage(
        page.context().browser()!,
        new URL(page.url()),
        page.viewportSize(),
        hasTouch,
    );
    for (const action of ['archive', 'save', 'delete']) {
        step = `prepare ${action} after another session removes the only model`;
        await create(page, 'model', 'Timer');
        await page.getByText('Ready', { exact: true }).waitFor();
        await button(page, 'Edit model Timer').click();
        const model = page.locator('li').filter({ hasText: 'Timer' });
        await model.getByLabel('Name', { exact: true }).fill('Draft timer');
        await button(page, 'Edit condition All').click();
        const condition = page.locator('li').filter({ hasText: 'Edit condition' });
        await condition.getByLabel('Name', { exact: true }).fill('Draft condition');
        await button(page, 'Delete control').click();
        const confirmation = page.getByLabel('Type Gate to confirm');
        await confirmation.fill('Gate');
        await page.getByText('1 model, 1 condition, 1 evaluation variant').waitFor();
        await other.goto(page.url());
        await button(other, 'Delete model Timer').click();
        await button(other, 'Confirm deletion').click();
        await other.getByText('Incomplete', { exact: true }).waitFor();
        step = `refresh readiness and deletion impact after stale model ${action}`;
        if (action === 'delete') {
            await button(page, 'Delete model Timer').click();
            await button(page, 'Confirm deletion').click();
        } else {
            await button(page, action === 'save' ? 'Save model' : 'Archive model Timer').click();
        }
        await button(page, 'Dismiss draft').waitFor();
        assert.equal(await model.getByLabel('Name', { exact: true }).inputValue(), 'Draft timer');
        await button(page, 'Dismiss draft').click();
        step = `check updated readiness and impact after dismissing the ${action} draft`;
        await page.getByText('Incomplete', { exact: true }).waitFor();
        await page.getByText('Missing a model', { exact: true }).waitFor();
        await page.getByRole('heading', { name: /^Models\s*0$/ }).waitFor();
        await page.getByText('0 models, 1 condition, 1 evaluation variant').waitFor();
        await page.getByText(/Review the updated impact/).waitFor();
        assert.equal(await confirmation.inputValue(), '');
        assert(await button(page, 'Permanently delete control').isDisabled());
        assert.equal(await condition.getByLabel('Name', { exact: true }).inputValue(), 'Draft condition');
        await condition.getByRole('button', { name: 'Cancel' }).click();
        await button(page, 'Cancel').click();
    }
    for (const [kind, action, removed] of [
        ['condition', 'archive', 'condition'],
        ['condition', 'delete', 'condition'],
        ['control', 'archive', 'control'],
        ['control', 'delete', 'control'],
        ['condition', 'save', 'condition'],
        ['condition', 'refresh', 'condition'],
        ['condition', 'save', 'control'],
        ['control', 'save', 'control'],
        ['condition', 'add', 'control'],
    ]) {
        const scenario = `${kind} ${action} after removing ${removed}`;
        const target = kind === 'control' ? 'control' : 'condition All';
        step = `edit before concurrent deletion of ${scenario}`;
        await other.goto(page.url());
        const openForm =
            action === 'add' ? 'Add condition' : kind === 'control' ? 'Edit control Gate' : 'Edit condition All';
        await button(page, openForm).click();
        const name = page.getByLabel('Name', { exact: true });
        const description = page.getByLabel('Description (optional)');
        assert.equal(await name.getAttribute('aria-required'), 'true');
        await name.fill('Unsaved name');
        await description.fill('Unsaved description');
        if (removed === 'condition') {
            await button(other, 'Delete condition All').click();
            await button(other, 'Confirm deletion').click();
            await button(other, 'Edit condition All').waitFor({ state: 'hidden' });
            await create(other, 'condition', 'All');
        } else {
            await button(other, 'Delete control').click();
            await other.getByLabel('Type Gate to confirm').fill('Gate');
            await button(other, 'Permanently delete control').click();
            await create(other, 'control', 'Gate');
            assert.notEqual(other.url(), page.url());
        }
        step = `retain unsaved fields after concurrent deletion of ${scenario}`;
        if (action === 'refresh') {
            await button(page, 'Archive control').click();
        } else {
            const method = action === 'delete' ? 'DELETE' : action === 'add' ? 'POST' : 'PUT';
            const response = page.waitForResponse((result) => result.request().method() === method);
            if (action === 'delete') {
                await button(page, `Delete ${target}`).click();
                if (kind === 'control') await page.getByLabel('Type Gate to confirm').fill('Gate');
                await button(page, kind === 'control' ? 'Permanently delete control' : 'Confirm deletion').click();
            } else {
                await button(page, action === 'archive' ? `Archive ${target}` : `Save ${kind}`).click();
            }
            assert.equal((await response).status(), 404);
        }
        if (removed === 'condition') {
            await button(page, 'Edit condition All').waitFor();
        } else {
            await button(page, 'Add model').waitFor({ state: 'hidden' });
        }
        await page
            .locator('form')
            .getByRole('alert')
            .filter({ hasText: /identifier.*retired/i })
            .waitFor();
        assert.equal(await name.inputValue(), 'Unsaved name');
        assert.equal(await name.getAttribute('aria-required'), null);
        assert.equal(await description.inputValue(), 'Unsaved description');
        assert.equal(await button(page, `Save ${kind}`).count(), 0);
        assert(!(await name.isEditable()));
        assert(!(await description.isEditable()));
        const draft =
            kind === 'control' || action === 'add' ? page : page.locator('li').filter({ hasText: 'Dismiss draft' });
        assert.equal(await draft.getByRole('button', { name: `Archive ${target}`, exact: true }).count(), 0);
        assert.equal(await draft.getByRole('button', { name: `Delete ${target}`, exact: true }).count(), 0);
        assert.equal(await button(page, 'Permanently delete control').count(), 0);
        assert.equal(await page.getByRole('dialog').count(), 0);
        if (removed === 'control') {
            assert.equal(await button(page, 'Edit condition All').count(), 0);
            assert.equal(await button(page, 'Archive control').count(), 0);
            assert.equal(await button(page, 'Delete control').count(), 0);
        }
        await button(page, 'Dismiss draft').click();
        await name.waitFor({ state: 'hidden' });
        if (removed === 'control') {
            assert.equal(await button(page, 'Edit control Gate').count(), 0);
        } else {
            assert.equal(await button(page, 'Edit condition All').count(), 1);
        }
        step = `verify unchanged replacement after ${scenario} deletion`;
        await page.goto(other.url());
        await button(page, 'Edit control Gate').waitFor();
        await button(page, 'Edit condition All').waitFor();
        if (removed === 'control') await button(page, 'Archive control').waitFor();
        await button(page, 'Archive condition All').waitFor();
        assert.equal(await page.getByText('Unsaved description').count(), 0);
    }
    await close();
}

async function deleteControl(page: Page, hasTouch: boolean) {
    step = 'protect the existing experiment and review a disposable control';
    const button = (name: string) => page.getByRole('button', { name, exact: true });
    assert(await button('Delete control').isDisabled());
    await page.getByRole('link', { name: 'Controls' }).click();
    await button('Create control').click();
    await page.getByLabel('Name', { exact: true }).fill('Gate');
    await button('Save control').click();
    await button('Archive condition All').click();
    await page.getByRole('checkbox', { name: 'Show archived conditions (1)' }).waitFor();
    await button('Delete control').click();
    await page.getByText('0 models, 1 condition, 1 evaluation variant', { exact: true }).waitFor();
    await page
        .locator('form')
        .getByText(/permanently retire/i)
        .waitFor();
    const typed = page.getByLabel('Type Gate to confirm');
    assert.equal(await typed.getAttribute('aria-required'), 'true');
    const confirm = button('Permanently delete control');
    await typed.fill('gate');
    assert(await confirm.isDisabled());
    await button('Cancel').click();
    await page.reload();
    await button('Delete control').click();
    assert.equal(await typed.inputValue(), '');
    await typed.fill('Gate');
    step = 'associate rejected deletion confirmation with the typed name';
    // The button prevents a mismatched name, so exercise the server rejection on the wire.
    await page.route(
        page.url(),
        (route) => route.continue({ postData: JSON.stringify({ ...route.request().postDataJSON(), name: 'gate' }) }),
        { times: 1 },
    );
    await confirm.click();
    await assertFieldError(typed, page.getByRole('alert').filter({ hasText: 'Type the control name exactly' }));
    await button('Cancel').click();
    await button('Delete control').click();
    assert.equal(await typed.getAttribute('aria-describedby'), null);
    assert.equal(await typed.getAttribute('aria-invalid'), 'false');
    await typed.fill('Gate');
    step = 'refresh control deletion impact after a concurrent addition';
    const { page: other, close } = await isolatedPage(
        page.context().browser()!,
        new URL(page.url()),
        page.viewportSize(),
        hasTouch,
    );
    await other.goto(page.url());
    await other.getByRole('button', { name: 'Add model' }).click();
    await other.getByLabel('Name', { exact: true }).fill('Timer');
    await other.getByRole('button', { name: 'Save model' }).click();
    await other.getByText('Timer', { exact: true }).waitFor();
    await close();
    step = 'reconfirm changed control deletion';
    await confirm.click();
    await page.getByRole('alert').filter({ hasText: 'experiment changed' }).waitFor();
    await page.getByText('1 model, 1 condition, 1 evaluation variant', { exact: true }).waitFor();
    assert.equal(await typed.inputValue(), '');
    assert(await confirm.isDisabled());
    assert(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth));
    await typed.fill('Gate');
    await confirm.click();
    await button('Create control').waitFor();
    await page.reload();
    await page.getByRole('link', { name: /Porch lighting/ }).waitFor();
    assert.equal(await page.getByRole('link', { name: /Gate/ }).count(), 0);
}

async function deleteDefinition(page: Page, hasTouch: boolean) {
    step = 'cancel definition deletion';
    const button = (name: string) => page.getByRole('button', { name, exact: true });
    const remove = button('Delete condition Rainy');
    await remove.click();
    const dialog = page.getByRole('dialog', { name: 'Delete condition Rainy?' });
    await dialog.waitFor();
    assert(await button('Cancel').evaluate((element) => document.activeElement === element));
    if (hasTouch) await button('Cancel').tap();
    else await page.keyboard.press('Escape');
    await dialog.waitFor({ state: 'hidden' });
    assert(await remove.evaluate((element) => document.activeElement === element));
    await page.reload();
    await remove.click();
    step = 'require fresh confirmation after rename and archive';
    const other = await isolatedPage(page.context().browser()!, new URL(page.url()), page.viewportSize(), hasTouch);
    await other.page.goto(page.url());
    await other.page.getByRole('button', { name: 'Edit condition Rainy' }).click();
    await other.page.getByLabel('Name', { exact: true }).fill('Wet');
    await other.page.getByRole('button', { name: 'Save condition' }).click();
    await other.page.getByText('Wet', { exact: true }).waitFor();
    await other.page.getByRole('button', { name: 'Archive condition Wet' }).click();
    await other.page.getByRole('checkbox', { name: 'Show archived conditions (1)' }).waitFor();
    await other.close();
    step = 'show stale deletion rejection with archived conditions hidden';
    await button('Confirm deletion').click();
    await page.getByRole('alert').filter({ hasText: 'confirm deletion again' }).waitFor();
    assert(!(await page.getByRole('checkbox', { name: 'Show archived conditions (1)' }).isChecked()));
    assert.equal(await page.getByRole('dialog').count(), 0);
    await button('Delete condition Wet').click();
    step = 'confirm deletion and reload';
    await page.getByRole('dialog', { name: 'Delete condition Wet?' }).waitFor();
    assert(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth));
    await button('Confirm deletion').click();
    await button('Delete condition Wet').waitFor({ state: 'hidden' });
    await page.reload();
    await page.getByText('All', { exact: true }).waitFor();
    assert.equal(await page.getByText('Wet', { exact: true }).count(), 0);
    assert.equal(await page.getByRole('checkbox', { name: /Show archived conditions/ }).count(), 0);
}

async function refreshBeforeReset(page: Page) {
    step = 'prevent reset while a refresh response is pending';
    const refresh = page.getByRole('button', { name: 'Refresh evidence' });
    const reset = page.getByRole('button', { name: 'Reset Sunset / All / Default' });
    let blocked = false;
    await page.route(
        '**/evidence',
        async (route) => {
            const response = await route.fetch();
            blocked = await reset.isDisabled();
            await route.fulfill({ response });
        },
        { times: 1 },
    );
    const refreshed = page.waitForResponse('**/evidence');
    await refresh.click();
    await refreshed;
    assert(blocked);
}

async function selectEvidenceFilters(page: Page, labels: { model: string; condition: string; variant: string }) {
    const selections = [
        ['Model', labels.model],
        ['Condition', labels.condition],
        ['Evaluation variant', labels.variant],
    ].map(([name, label]) => ({ select: page.getByRole('combobox', { name, exact: true }), label }));
    for (const { select, label } of selections) await select.selectOption({ label });
    return async () => {
        for (const { select, label } of selections)
            assert.equal(await select.locator('option:checked').innerText(), label);
    };
}

async function resetArchivedEvidence(page: Page, hasTouch: boolean, database: string, strict: string) {
    step = 'review and cancel an archived evidence reset';
    const reset = (target: Page) => target.getByRole('button', { name: 'Reset Sunset / All / Default' });
    const confirm = (target: Page) => target.getByRole('button', { name: 'Confirm reset' });
    await reset(page).click();
    const dialog = page.getByRole('dialog');
    for (const value of [
        'Porch lighting',
        'Sunset',
        'All',
        'Default',
        '9223372036854775807 ms',
        '0 ms',
        '9223372036854775807',
        '9007199254740993',
    ]) {
        await dialog.getByText(value, { exact: true }).waitFor();
    }
    assert.equal(await dialog.getByText('Archived', { exact: true }).count(), 4);
    assert.match(await dialog.innerText(), /delayed contribution.*senders/is);
    assert(await dialog.evaluate((element) => element.scrollWidth <= element.clientWidth));
    await dialog.getByRole('button', { name: 'Cancel' }).click();
    await page.reload();
    await refreshBeforeReset(page);
    await reset(page).click();
    step = 'recover when the reset request never reaches the server';
    await page.route('**/evidence', (route) => route.abort(), { times: 1 });
    await cancelUnconfirmedReset(page);
    await refreshBeforeReset(page);
    await reset(page).click();
    assert.equal(await dialog.getByRole('alert').count(), 0);
    step = 'require a new review when totals change';
    const db = new DatabaseSync(database);
    try {
        db.prepare(`INSERT INTO combination_totals (control_id, model_id, condition_id, variant_id, acceptable_ms)
            SELECT control_id, model_id, condition_id, ?, 42 FROM combination_totals WHERE acceptable_ms = 9223372036854775807`).run(
            strict,
        );
        db.exec('UPDATE combination_totals SET unacceptable_ms = 123 WHERE acceptable_ms = 9223372036854775807');
    } finally {
        db.close();
    }
    await confirm(page).click();
    await page.getByRole('alert').filter({ hasText: 'Evidence changed' }).waitFor();
    assert.equal(await dialog.count(), 0);
    await reset(page).click();
    await dialog.getByText('123 ms', { exact: true }).waitFor();
    const peer = await isolatedPage(page.context().browser()!, new URL(page.url()), page.viewportSize(), hasTouch);
    await peer.page.goto(page.url());
    step = 'keep archived filters after resetting the last matching row';
    const checkFilters = await selectEvidenceFilters(peer.page, {
        model: 'Archived: Sunset',
        condition: 'Archived: All',
        variant: 'Archived: Default',
    });
    await refreshBeforeReset(peer.page);
    await reset(peer.page).click();
    step = 'block refresh during reset and restore it after success';
    const refresh = peer.page.getByText('Refresh evidence', { exact: true });
    let refreshBlocked = false;
    await peer.page.route(
        '**/evidence',
        async (route) => {
            refreshBlocked = await refresh.isDisabled();
            await route.continue();
        },
        { times: 1 },
    );
    await confirm(peer.page).click();
    await peer.page.getByText('No evidence matches these filters.').waitFor();
    assert(refreshBlocked);
    assert(await refresh.isEnabled());
    await checkFilters();
    await peer.page.getByRole('button', { name: 'Clear filters' }).click();
    await peer.page.getByText('42 ms', { exact: true }).waitFor();
    assert.equal(await reset(peer.page).count(), 0);
    step = 'explain a concurrent archived reset';
    await peer.close();
    await confirm(page).click();
    await page.getByRole('alert').filter({ hasText: 'already cleared' }).waitFor();
    await page.reload();
    await page.getByText('42 ms', { exact: true }).waitFor();
    assert.equal(await reset(page).count(), 0);
}

async function archiveExperiment(
    page: Page,
    detail: string,
    hasTouch: boolean,
    copied: Map<string, string>,
    database: string,
) {
    step = 'archive definitions and suspend a control';
    const button = (name: string) => page.getByRole('button', { name, exact: true });
    const text = (name: string) => page.getByText(name, { exact: true });
    const show = (group: string) => page.getByRole('checkbox', { name: `Show archived ${group} (1)` });
    await button('Archive model Twilight').click();
    await text('Missing a model').waitFor();
    await button('Archive control').click();
    await text('All combinations are suspended.').waitFor();
    await button('Archive condition Any time').click();
    await show('conditions').waitFor();
    await button('Archive evaluation variant Standard').click();
    await show('evaluation variants').waitFor();
    await page.reload();
    await show('models').waitFor();
    for (const label of ['Twilight', 'Any time', 'Standard']) assert.equal(await text(label).count(), 0);
    assert.equal(await button('Copy ID for model Twilight').count(), 0);
    await show('models').check();
    await show('conditions').check();
    await show('evaluation variants').check();
    assert.equal(await page.getByText(/Evidence prevents deletion/).count(), 4);
    await editMetadata(page, [
        ['control', 'Porch lights', 'Porch lighting'],
        ['condition', 'Any time', 'All'],
        ['evaluation variant', 'Standard', 'Default'],
        ['model', 'Twilight', 'Sunset'],
    ]);
    await page.reload();
    await text('All combinations are suspended.').waitFor();
    await show('models').check();
    assert.equal(await copyId(page, 'control Porch lighting', hasTouch), copied.get('control Porch lighting'));
    assert.equal(await copyId(page, 'model Sunset', hasTouch), copied.get('model Sunset'));
    await manualCopy(page, hasTouch, copied.get('model Sunset')!, true);
    await page.reload();
    step = 'inspect archived evidence after reload';
    await page.getByRole('link', { name: 'Evidence', exact: true }).click();
    await text('106751991167d 7h 12m 55s 807ms').waitFor();
    await page.reload();
    for (const value of [
        'Porch lighting',
        'Sunset',
        'All',
        'Default',
        '0s',
        '9223372036854775807 ms',
        '9223372036854775807',
        '9007199254740993',
    ]) {
        await text(value).waitFor();
    }
    assert.equal(await text('Archived').count(), 4);
    for (const label of ['Archived: Sunset', 'Archived: All', 'Archived: Default']) {
        assert.equal(await page.getByRole('option', { name: label, exact: true }).count(), 1);
    }
    const archivedRows = await downloadEvidence(page, hasTouch);
    assert(archivedRows.some((row) => row.includes(',Porch lighting,true,') && row.includes(',Sunset,true,')));
    for (const view of ['Rankings', 'Compare']) {
        await navigateControl(page, hasTouch, view);
        await text('Porch lighting (Archived)').waitFor();
        assert.deepEqual(await downloadEvidence(page, hasTouch), archivedRows);
    }
    await navigateControl(page, hasTouch, 'Evidence');
    await resetArchivedEvidence(page, hasTouch, database, copied.get('evaluation variant Strict')!);
    assert(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth));
    await page.getByRole('link', { name: 'Experiment' }).click();
    step = 'restore All while suspended';
    await show('conditions').check();
    await text('All').waitFor();
    assert.equal(await text('Default').count(), 0);
    await button('Reactivate condition All').click();
    await show('conditions').waitFor({ state: 'hidden' });
    step = 'add a model while suspended';
    await button('Add model').click();
    await page.getByLabel('Name', { exact: true }).fill('Twilight');
    await button('Save model').click();
    await text('Twilight').waitFor();
    await text('All combinations are suspended.').waitFor();
    await page.getByRole('link', { name: 'Controls' }).click();
    await show('controls').waitFor();
    const summary = page.getByRole('link', { name: /Porch lighting/ });
    assert.equal(await summary.count(), 0);
    await show('controls').check();
    assert.match(await summary.innerText(), /Archived[\s\S]*1 model[\s\S]*2 conditions[\s\S]*1 evaluation variant/i);
    await summary.click();
    step = 'distinguish model names from unrestricted and archived choices';
    for (const model of ['Any', 'Sunset (Archived)']) {
        await button('Add model').click();
        await page.getByLabel('Name', { exact: true }).fill(model);
        await button('Save model').click();
        await text(model).waitFor();
    }
    await page.getByRole('link', { name: 'Evidence', exact: true }).click();
    const models = page.getByRole('combobox', { name: 'Model', exact: true });
    await models.waitFor();
    assert.deepEqual((await models.getByRole('option').allTextContents()).sort(), [
        'Active: Any',
        'Active: Sunset (Archived)',
        'Active: Twilight',
        'Any',
        'Archived: Sunset',
    ]);
    await page.getByRole('link', { name: 'Experiment' }).click();
    step = 'reactivate and reload the same experiment';
    await button('Reactivate control').click();
    await text('Ready').waitFor();
    await page.reload();
    await text('Ready').waitFor();
    assert.equal(page.url(), detail);
    await text('All').waitFor();
    await text('Twilight').waitFor();
    await show('models').check();
    await show('evaluation variants').check();
    await button('Reactivate evaluation variant Default').click();
    await show('evaluation variants').waitFor({ state: 'hidden' });
    await button('Reactivate model Sunset').click();
    await show('models').waitFor({ state: 'hidden' });
    await page.reload();
    await text('Sunset').waitFor();
    await text('Default').waitFor();
    assert(await button('Delete evaluation variant Default').isEnabled());
    assert(await button('Delete evaluation variant Strict').isDisabled());
    assert(await button('Delete model Sunset').isDisabled());
    for (const [label, id] of copied) assert.equal(await copyId(page, label, hasTouch), id);
    assert(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth));
}

async function editMetadata(page: Page, edits: [string, string, string][]) {
    for (const [kind, original, revised] of edits) {
        step = `recover invalid ${kind} edit`;
        await page.getByRole('button', { name: `Edit ${kind} ${original}`, exact: true }).click();
        await page.getByText(/Corrections only.*new definition/).waitFor();
        const name = page.getByLabel('Name', { exact: true });
        assert.equal(await name.inputValue(), original);
        await name.fill('   ');
        const description = page.getByLabel('Description (optional)');
        await description.fill('Draft description');
        const save = page.getByRole('button', { name: `Save ${kind}` });
        await save.click();
        await page.getByRole('alert').waitFor();
        assert.equal(await description.inputValue(), 'Draft description');
        await name.fill(revised);
        await save.click();
        await save.waitFor({ state: 'hidden' });
        await page.getByText(revised, { exact: true }).waitFor();
    }
}

async function invalidArchivedDraft(page: Page, other: Page, kind: string, label: string, sibling: string) {
    step = `retain invalid ${kind} draft after concurrent archive`;
    const button = (target: Page, name: string) => target.getByRole('button', { name, exact: true });
    await button(page, `Edit ${kind} ${label}`).click();
    const name = page.getByLabel('Name', { exact: true });
    const description = page.getByLabel('Description (optional)');
    await name.fill('   ');
    await description.fill('Unfinished draft');
    for (const entry of [sibling, label]) {
        const archive = button(other, `Archive ${kind} ${entry}`);
        await archive.click();
        await archive.waitFor({ state: 'hidden' });
    }
    await button(page, `Save ${kind}`).click();
    await button(page, 'I reviewed the latest values').waitFor();
    assert(await button(page, `Save ${kind}`).isDisabled());
    assert.equal(await name.getAttribute('aria-invalid'), 'true');
    const show = page.getByRole('checkbox', { name: `Show archived ${kind}s (2)` });
    assert(!(await show.isChecked()));
    const unrelated = button(page, `Reactivate ${kind} ${sibling}`);
    assert.equal(await unrelated.count(), 0);
    assert.equal(await name.inputValue(), '   ');
    assert.equal(await description.inputValue(), 'Unfinished draft');
    step = `keep the current ${kind} draft across filter changes until cancel`;
    await description.fill('Revised draft');
    await show.check();
    await unrelated.waitFor();
    await show.uncheck();
    assert.equal(await unrelated.count(), 0);
    assert.equal(await description.inputValue(), 'Revised draft');
    await button(page, 'Cancel').click();
    assert.equal(await page.getByText(label, { exact: true }).count(), 0);
    await show.check();
    await unrelated.click();
    await unrelated.waitFor({ state: 'hidden' });
    await button(page, `Reactivate ${kind} ${label}`).click();
    await button(page, `Archive ${kind} ${label}`).waitFor();
    await other.reload();
}

async function conflictingEdits(page: Page, hasTouch: boolean, modelId: string) {
    const { page: other, close } = await isolatedPage(
        page.context().browser()!,
        new URL(page.url()),
        page.viewportSize(),
        hasTouch,
    );
    await other.goto(page.url());
    await invalidArchivedDraft(page, other, 'condition', 'Rainy', 'Any time');
    await invalidArchivedDraft(page, other, 'evaluation variant', 'Strict', 'Standard');
    await page.getByRole('button', { name: 'Edit model Dusk' }).click();
    const name = page.getByLabel('Name', { exact: true });
    const description = page.getByLabel('Description (optional)');
    await name.fill('Twilight');
    await description.fill('My changes');
    const save = page.getByRole('button', { name: 'Save model' });
    for (const label of ['Evening', 'Night']) {
        step = `review intervening model change to ${label}`;
        await other.getByRole('button', { name: /^Edit model / }).click();
        await other.getByLabel('Name', { exact: true }).fill(label);
        await other.getByLabel('Description (optional)').fill(`Latest ${label}`);
        await other.getByRole('button', { name: 'Save model' }).click();
        await other.getByRole('button', { name: 'Save model' }).waitFor({ state: 'hidden' });
        await other.getByText(label, { exact: true }).waitFor();
        if (label === 'Evening') {
            step = 'retain a stale draft after another session archives the model';
            await other.getByRole('button', { name: 'Archive model Evening' }).click();
            await other.getByRole('checkbox', { name: 'Show archived models (1)' }).check();
        }
        await save.click();
        const conflict = page.getByRole('alert');
        await conflict.getByText(label, { exact: true }).waitFor();
        await conflict.getByText(`Latest ${label}`, { exact: true }).waitFor();
        await page.getByText('Missing a model', { exact: true }).waitFor();
        await page.getByRole('button', { name: `Reactivate model ${label}` }).waitFor();
        assert.equal(await copyId(page, `model ${label}`, hasTouch), modelId);
        assert.equal(await name.inputValue(), 'Twilight');
        assert.equal(await description.inputValue(), 'My changes');
        assert(await save.isDisabled());
        assert(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth));
        await page.getByRole('button', { name: 'I reviewed the latest values' }).click();
    }
    await save.click();
    await save.waitFor({ state: 'hidden' });
    step = 'hide the archived model after saving';
    const show = page.getByRole('checkbox', { name: 'Show archived models (1)' });
    assert(!(await show.isChecked()));
    assert.equal(await page.getByText('Twilight', { exact: true }).count(), 0);
    await show.check();
    await page.getByRole('button', { name: 'Reactivate model Twilight' }).click();
    await page.getByText('Ready', { exact: true }).waitFor();
    await other.reload();
    await other.getByText('My changes', { exact: true }).waitFor();
    await close();
}

async function isolatedPage(
    browser: Browser,
    url: URL,
    viewport: { width: number; height: number } | null,
    hasTouch: boolean,
) {
    const page = await browser.newPage({ viewport, hasTouch, serviceWorkers: 'block' });
    page.setDefaultTimeout(5000);
    let blocked = false;
    await page.context().route('**/*', (route) => {
        if (new URL(route.request().url()).origin === url.origin) return route.continue();
        blocked = true;
        return route.abort();
    });
    async function close() {
        await page.close();
        step = 'check for cross-origin requests';
        assert(!blocked);
    }
    return { page, close };
}

function runTrial(cwd: string, action: string, status = 0, input = '') {
    const result = spawnSync('./trial', [action, 'sample'], { cwd, input, encoding: 'utf8', timeout: 10000 });
    assert.equal(result.status, status);
    const output = result.stdout + result.stderr;
    assert(!/bearer|authorization|[a-f0-9]{64}|[a-f0-9-]{36}|acceptable_ms|control_id/i.test(output));
    return result;
}

async function evidenceRehearsal(page: Page, cwd: string, restarted: boolean) {
    const button = (name: string) => page.getByRole('button', { name, exact: true });
    const link = (name: string) => page.getByRole('link', { name, exact: true }).click();
    const text = (name: string) => page.getByText(name, { exact: true }).waitFor();
    const sender = (action: string, expected: string, status = 0) => {
        const { stdout, stderr } = runTrial(cwd, action, status);
        assert((stdout + stderr).includes(expected));
    };
    const refresh = async () => {
        const response = page.waitForResponse('**/evidence');
        await button('Refresh evidence').click();
        await response;
        await button('Refresh evidence').click({ trial: true });
    };
    const totals = async (state: 'initial' | 'accumulated' | 'archived') => {
        const row = page.locator('tbody tr').filter({ has: button('Reset Sunset / All / Default') });
        await row.waitFor();
        const initial = state === 'initial';
        const expected = [
            ['Model', state === 'archived' ? 'Sunset Archived' : 'Sunset Active'],
            ['Condition', 'All Active'],
            ['Evaluation variant', 'Default Active'],
            ['Acceptable duration', initial ? '1m 60000 ms' : '1m 30s 90000 ms'],
            ['Unacceptable duration', initial ? '0s 0 ms' : '5s 5000 ms'],
            ['Transitions to acceptable', initial ? '0' : '2'],
            ['Transitions to unacceptable', initial ? '0' : '1'],
        ];
        const headers = await page.locator('thead th').allInnerTexts();
        for (const [label, value] of expected) {
            step = `check ${state} ${label} for Sunset / All / Default`;
            const index = headers.indexOf(label);
            assert(index >= 0);
            const cell = row.locator('td').nth(index);
            assert.equal(await cell.locator(':scope > span').textContent(), label);
            assert.equal((await cell.locator(':scope > div').innerText()).replace(/\s+/g, ' '), value);
        }
    };
    const show = page.getByRole('checkbox', { name: 'Show archived models (1)' });
    const remove = button('Delete model Sunset');
    await page.getByRole('link', { name: /Garden lights/ }).click();
    if (!restarted) {
        step = 'accumulate trial evidence through the sender';
        await link('Evidence');
        await totals('initial');
        const active = await selectEvidenceFilters(page, {
            model: 'Active: Sunset',
            condition: 'Active: All',
            variant: 'Active: Default',
        });
        sender('send', 'Accepted');
        await refresh();
        await totals('accumulated');
        await active();
        sender('retry', 'Duplicate');
        await refresh();
        await totals('accumulated');
        await active();
        step = 'reject a fresh trial contribution after archive';
        await link('Experiment');
        await button('Archive model Sunset').click();
        await show.check();
        assert(await remove.isDisabled());
        sender('send', 'inactive', 1);
        await link('Evidence');
        await totals('archived');
        step = 'clear archived trial evidence while preserving filters';
        const archived = await selectEvidenceFilters(page, {
            model: 'Archived: Sunset',
            condition: 'Active: All',
            variant: 'Active: Default',
        });
        await button('Reset Sunset / All / Default').click();
        await button('Confirm reset').click();
        await text('No evidence yet.');
        await archived();
        await button('Clear filters').click();
        await link('Experiment');
    }
    step = 'verify archived deletion eligibility and duplicate protection after clearing';
    await show.check();
    assert(await remove.isEnabled());
    await link('Evidence');
    await text('No evidence yet.');
    sender('retry', 'Duplicate');
    await refresh();
    await text('No evidence yet.');
    await page.reload();
    await text('No evidence yet.');
}

async function analyticsTrial(page: Page, cwd: string, hasTouch: boolean, restored: boolean) {
    step = 'inspect the original narrow-window leader';
    await page.getByRole('link', { name: /Evening lighting/ }).click();
    await page.getByRole('heading', { name: 'Evening lighting' }).waitFor();
    await navigateControl(page, hasTouch, 'Rankings');
    const variant = page.getByRole('combobox', { name: 'Evaluation variant' });
    const cell = (name: RegExp) => page.getByRole('cell', { name });
    const button = (name: string) => page.getByRole('button', { name, exact: true });
    const toggle = (name: string) => page.getByRole('checkbox', { name, exact: true }).click();
    await variant.selectOption({ label: '±5 minutes' });
    const original = cell(/84.00%.*Rank 1/);
    await original.waitFor();
    await original.getByRole('button', { name: 'Inspect Sunset / All' }).click();
    const dialog = page.getByRole('dialog');
    await dialog.getByText('84000 ms', { exact: true }).waitFor();
    await dialog.getByText('16000 ms', { exact: true }).waitFor();
    await button('Close').click();
    if (restored) return;

    step = 'reverse the leader and explain missing Weekday scores';
    await variant.selectOption({ label: '±30 minutes' });
    await cell(/96.00%.*Rank 1/)
        .getByRole('button', { name: 'Inspect Fixed time / All' })
        .waitFor();
    await cell(/Insufficient evidence.*No transitions/).waitFor();
    await cell(/No evidence/).waitFor();
    step = 'rerank without Weekday and include archived Timer';
    await variant.selectOption({ label: '±5 minutes' });
    await cell(/62.00%.*Rank 3/).waitFor();
    await toggle('Weekday');
    await cell(/62.00%.*Rank 2/).waitFor();
    await toggle('Weekday');
    await cell(/62.00%.*Rank 3/).waitFor();
    await toggle('Weekend');
    await page.getByRole('columnheader', { name: 'Weekend' }).waitFor({ state: 'hidden' });
    await toggle('Timer (Archived)');
    await cell(/80.00%.*Rank 2/).waitFor();

    step = 'compare the selected population and inspect exclusions';
    await navigateControl(page, hasTouch, 'Compare');
    await page.getByText('6 selected · 3 compared · 3 excluded').waitFor();
    await page.getByText('↑ 1 · ↓ 2 · → 0').waitFor();
    await page.locator('summary').filter({ hasText: 'Excluded pairs' }).click();
    const excluded = page.getByRole('list', { name: 'Excluded pairs' }).getByRole('listitem');
    await excluded.filter({ hasText: /Sunset.*Weekday.*Insufficient evidence/s }).waitFor();
    await excluded.filter({ hasText: /Fixed time.*Weekday.*70.00%.*No evidence/s }).waitFor();
    step = 'trace Fixed time from third to first and switch to archived Timer';
    const slopes = page.getByRole('figure', { name: 'Shared ranks' });
    const row = (name: RegExp) => page.getByRole('row', { name });
    const pinned = (name: RegExp) => slopes.getByRole('button', { name, pressed: true });
    async function selectEnd(name: RegExp) {
        const end = slopes.getByRole('button', { name });
        if (hasTouch) await end.tap();
        else await end.press('Enter');
    }
    await selectEnd(/^Fixed time All 62.00% 3$/);
    await pinned(/^Fixed time All 96.00% 1 Climb 2 places/).waitFor();
    await selectEnd(/^Timer \(Archived\) All 80.00% 2$/);
    await pinned(/^Timer \(Archived\) All 80.00% 3 Fall 1 place/).waitFor();
    await selectEnd(/^Timer \(Archived\) All 80.00% 3 Fall/);
    assert.equal(await slopes.getByRole('button', { pressed: true }).count(), 0);
    await button('Table').click();
    await row(/Fixed time All 62.00% .* 3 96.00% .* 1 [+]34.00 pp Climb 2 places/).waitFor();
    step = 'trace from the alternative after Swap and reconcile with the table';
    await button('Slope chart').click();
    await slopes.waitFor();
    await button('Swap').click();
    await selectEnd(/^Fixed time All 62.00% 3 Fall 2 places/);
    await pinned(/^Fixed time All 96.00% 1$/).waitFor();
    await button('Table').click();
    await row(/Fixed time All 96.00% .* 1 62.00% .* 3 -34.00 pp Fall 2 places/).waitFor();

    const csv = await downloadCsv(page, hasTouch);
    const rows = csv.trimEnd().split('\r\n');
    assert.equal(rows.length, 28);
    assert(rows.some((line) => line.includes(',Timer,true,') && line.endsWith(',80000,20000,1,1')));
    assert(rows.some((line) => line.includes(',Weekend,false,') && line.endsWith(',Exact,true,0,0,0,0')));
    step = 'compare downloaded bytes with the authenticated CSV';
    const match = runTrial(cwd, 'check-export', 0, csv);
    assert(match.stdout === 'CSV matches the authenticated export.\n');
    assert(match.stderr === '');
    step = 'keep the comparison stable until explicit refresh';
    const before = await page.locator('tbody').innerText();
    runTrial(cwd, 'send');
    const stale = runTrial(cwd, 'check-export', 1, csv);
    assert(stale.stderr === 'CSV mismatch. Download again without changing the trial.\n');
    assert(stale.stdout === '');
    assert.equal(await page.locator('tbody').innerText(), before);
    await refreshReport(page, hasTouch);
    await row(/Sunset All 91.00% .* 2 89.06% .* 1/).waitFor();
}

async function trial(page: Page, url: URL, scenario: string, hasTouch: boolean, cwd: string) {
    step = 'check trial collection';
    await page.goto(url.href);
    if (scenario === 'analytics' || scenario === 'restored')
        return analyticsTrial(page, cwd, hasTouch, scenario === 'restored');
    if (scenario === 'rehearsal' || scenario === 'restarted')
        return evidenceRehearsal(page, cwd, scenario === 'restarted');
    if (scenario === 'empty') {
        const first = page.getByRole('button', { name: 'Create your first control' });
        await first.waitFor();
        if (hasTouch) {
            await first.click();
            await page.getByLabel('Name', { exact: true }).fill('Test fan');
            await page.getByRole('button', { name: 'Save control' }).click();
            await page.getByRole('heading', { name: 'Test fan' }).waitFor();
        }
        return;
    }
    const ready = page.getByRole('link', { name: /Garden lights/ });
    await ready.waitFor();
    assert.match(await ready.innerText(), /Ready/i);
    assert.match(await ready.innerText(), /Has evidence/);
    assert.match(await page.getByRole('link', { name: /Hall fan/ }).innerText(), /Incomplete/i);
    await page.getByRole('checkbox', { name: 'Show archived controls (1)' }).check();
    await page.getByRole('link', { name: /Old lamp/ }).waitFor();
    await ready.click();
    step = 'check trial evidence and edit model';
    if (scenario === 'existing-clock') {
        await page.getByRole('button', { name: 'Add model' }).click();
        await page.getByLabel('Name', { exact: true }).fill('clock');
        await page.getByRole('button', { name: 'Save model' }).click();
        await page.getByText('clock', { exact: true }).waitFor();
        return;
    }
    if (scenario === 'saved') {
        await page.getByText('Clock', { exact: true }).waitFor();
        return;
    }
    await page.getByRole('button', { name: 'Edit model Sunset' }).click();
    const warning = page.getByText(/Corrections only/);
    await warning.waitFor();
    await page.getByRole('button', { name: 'Cancel' }).click();
    await page.getByRole('button', { name: 'Edit model Timer' }).click();
    await page.getByRole('button', { name: 'Save model' }).waitFor();
    const name = page.getByLabel('Name', { exact: true });
    assert.equal(await name.inputValue(), 'Timer');
    assert.equal(await warning.count(), 0);
    if (hasTouch) {
        const replacement = scenario === 'lowercase' ? 'clock' : 'Clock';
        await name.fill(replacement);
        await page.getByRole('button', { name: 'Save model' }).click();
        await page.getByText(replacement, { exact: true }).waitFor();
    }
}

async function run() {
    const [, , target, width, databaseOrTrialRoot, scenario] = process.argv;
    const viewports = [
        { viewport: { width: 1280, height: 800 }, hasTouch: false },
        { viewport: { width: 375, height: 812 }, hasTouch: true },
    ];
    step = 'require a supported viewport width';
    const selected = viewports.filter(({ viewport }) => width === undefined || viewport.width === Number(width));
    assert(selected.length > 0);
    if (width && !scenario) {
        step = 'require an existing disposable SQLite file for controls';
        assert(databaseOrTrialRoot && lstatSync(databaseOrTrialRoot).isFile());
    }
    step = 'launch Chromium (run ./setup to install it)';
    const browser = await chromium.launch();
    try {
        step = 'parse target URL';
        const url = new URL(target);
        for (const { viewport, hasTouch } of selected) {
            console.log(`Chromium controls ${viewport.width}x${viewport.height}`);
            step = 'open isolated page';
            const { page, close } = await isolatedPage(browser, url, viewport, hasTouch);
            if (scenario) {
                await trial(page, url, scenario, hasTouch, databaseOrTrialRoot);
                await close();
                continue;
            }
            await collection(page, url);
            if (width) await controls(page, url, hasTouch, databaseOrTrialRoot);
            await close();
        }
    } finally {
        await browser.close();
    }
}

run().catch(() => {
    console.error(`FAILED Chromium controls at step "${step}"`);
    process.exitCode = 1;
});
