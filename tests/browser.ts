import assert from 'node:assert/strict';
import { chromium, type Page } from 'playwright';

let step = 'launch Chromium (run ./setup to install it)';

async function welcome(page: Page, url: URL) {
    step = 'load home page';
    assert.equal((await page.goto(url.href))?.status(), 200);
    step = 'find lighting comparison';
    await page.getByRole('heading', { name: 'Evening lighting' }).waitFor();
    step = 'Tab to timing window';
    await page.keyboard.press('Tab');
    const tight = page.getByRole('radio', { name: '±5 min', exact: true });
    const wide = page.getByRole('radio', { name: '±30 min', exact: true });
    assert(await tight.evaluate((element) => element.matches(':focus-visible')));
    step = 'identify synthetic example';
    assert.equal(await page.title(), 'Home Automation Analytics');
    await page.getByText('Home Automation Analytics', { exact: true }).waitFor();
    await page.getByText('Synthetic example', { exact: true }).waitFor();

    const ranks = page.getByRole('listitem');
    async function checkRanks(first: RegExp, second: RegExp) {
        await ranks.nth(0).filter({ hasText: first }).waitFor();
        await ranks.nth(1).filter({ hasText: second }).waitFor();
        assert(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth));
    }

    step = 'check initial ranks and horizontal fit';
    assert(await tight.isChecked());
    await checkRanks(/Sunset.*84%/, /Fixed time.*62%/);
    step = 'widen window and check reversed ranks';
    await page.keyboard.press('ArrowRight');
    assert(await wide.isChecked());
    await checkRanks(/Fixed time.*96%/, /Sunset.*91%/);
    step = 'restore original ranks';
    await page.keyboard.press('ArrowLeft');
    assert(await tight.isChecked());
    await checkRanks(/Sunset.*84%/, /Fixed time.*62%/);
}

async function run() {
    const browser = await chromium.launch();
    try {
        step = 'parse target URL';
        const url = new URL(process.argv[2]);
        for (const viewport of [
            { width: 1280, height: 800 },
            { width: 375, height: 812 },
        ]) {
            console.log(`Chromium welcome ${viewport.width}x${viewport.height}`);
            step = 'open isolated page';
            const page = await browser.newPage({ viewport, serviceWorkers: 'block' });
            page.setDefaultTimeout(5000);
            let blocked = false;
            await page.route('**/*', (route) => {
                if (new URL(route.request().url()).origin === url.origin) return route.continue();
                blocked = true;
                return route.abort();
            });
            await welcome(page, url);
            step = 'check for cross-origin requests';
            assert(!blocked);
            await page.close();
        }
    } finally {
        await browser.close();
    }
}

run().catch(() => {
    console.error(`FAILED Chromium welcome at step "${step}"`);
    process.exitCode = 1;
});
