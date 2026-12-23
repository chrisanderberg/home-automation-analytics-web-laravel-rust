import assert from 'node:assert/strict';
import { chromium, type Page } from 'playwright';

let step = 'launch Chromium (run ./setup to install it)';

async function welcome(page: Page, url: URL) {
    step = 'load home page';
    assert.equal((await page.goto(url.href))?.status(), 200);
    step = 'find welcome heading';
    await page.getByRole('heading', { name: "Let's get started" }).waitFor();
    step = 'fit content within viewport';
    assert(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth));

    for (const name of ['Documentation', 'Laravel Rust', 'Deploy now']) {
        step = `Tab to ${name}`;
        await page.keyboard.press('Tab');
        const link = page.getByRole('link', { name, exact: true });
        assert(await link.isVisible());
        assert(await link.evaluate((element) => element.matches(':focus-visible')));
    }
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
            await page.route('**/*', (route) =>
                new URL(route.request().url()).origin === url.origin ? route.continue() : route.abort(),
            );
            await welcome(page, url);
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
