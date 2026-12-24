import inertia from '@inertiajs/vite';
import tailwindcss from '@tailwindcss/vite';
import react from '@vitejs/plugin-react';
import laravel from 'laravel-vite-plugin';
import { defineConfig, lazyPlugins } from 'vite-plus';

const root = import.meta.dirname.replace(/[\\*?[\]{}()!+@|]/g, '\\$&');
const privateDirectories = ['storage', 'target'];
const ignoredPaths = privateDirectories.map((name) => `${import.meta.dirname}/${name}`);

export default defineConfig(({ isSsrBuild }) => ({
    lint: {
        ignorePatterns: ['public/**', 'bootstrap/ssr/**', 'storage/**', 'target/**'],
        options: { denyWarnings: true, typeAware: true, typeCheck: true },
    },
    fmt: {
        printWidth: 120,
        tabWidth: 4,
        singleQuote: true,
        ignorePatterns: ['**/*.md', 'resources/views/**'],
    },
    plugins: lazyPlugins(() => [
        laravel({
            input: 'resources/js/app.tsx',
            refresh: false,
            detectTls: false,
        }),
        // The Laravel refresh plugin treats literal checkout paths as globs.
        {
            name: 'refresh-views',
            configureServer({ watcher, ws }) {
                const refresh = (path: string) => {
                    if (path.startsWith(`${import.meta.dirname}/resources/views/`)) {
                        ws.send({ type: 'full-reload', path: '*' });
                    }
                };
                watcher.on('add', refresh).on('change', refresh);
            },
        },
        inertia(),
        react(),
        tailwindcss(),
    ]),
    ssr: isSsrBuild ? { noExternal: true } : undefined,
    server: {
        host: 'localhost',
        fs: {
            deny: [
                '.env',
                '.env.*',
                '*.{crt,pem,key,p12,pfx,cer,der}',
                '.npmrc',
                '.yarnrc.yml',
                '**/.git/**',
                ...privateDirectories.map((name) => `${root}/${name}/**`),
            ],
        },
        watch: {
            ignored: (path) => ignoredPaths.some((dir) => path === dir || path.startsWith(`${dir}/`)),
        },
    },
}));
