import inertia from '@inertiajs/vite';
import tailwindcss from '@tailwindcss/vite';
import vue from '@vitejs/plugin-vue';
import laravel from 'laravel-vite-plugin';
import { defineConfig, lazyPlugins } from 'vite-plus';

export default defineConfig({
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
            input: 'resources/js/app.ts',
            refresh: ['resources/views/**'],
            detectTls: false,
        }),
        inertia(),
        vue(),
        tailwindcss(),
    ]),
    resolve: {
        alias: {
            '@': '/resources/js',
        },
    },
    build: {
        // OpenCC 的简繁词典只在用户切换语言时按需加载，单块约 1.1 MB；
        // 首屏不会请求它，因此提高警告阈值而不是把词典硬塞回共享 chunk。
        chunkSizeWarningLimit: 1200,
    },
    server: {
        host: 'localhost',
        watch: { ignored: ['**/storage/**', '**/target/**'] },
    },
});
