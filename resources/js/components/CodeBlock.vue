<script setup lang="ts">
import { computed, onBeforeUnmount, ref } from 'vue';
import hljs from 'highlight.js/lib/core';
import c from 'highlight.js/lib/languages/c';
import cpp from 'highlight.js/lib/languages/cpp';
import delphi from 'highlight.js/lib/languages/delphi';
import plaintext from 'highlight.js/lib/languages/plaintext';
import python from 'highlight.js/lib/languages/python';
import Icon from './ui/Icon.vue';

hljs.registerLanguage('c', c);
hljs.registerLanguage('cpp', cpp);
hljs.registerLanguage('pascal', delphi);
hljs.registerLanguage('delphi', delphi);
hljs.registerLanguage('plaintext', plaintext);
hljs.registerLanguage('python', python);

const props = withDefaults(
    defineProps<{
        code?: string | null;
        language?: string;
        showLineNumbers?: boolean;
    }>(),
    { language: 'plaintext', showLineNumbers: true },
);

const LANGUAGE_ALIASES: Record<string, string> = {
    'c++': 'cpp',
    cxx: 'cpp',
    pas: 'pascal',
    py: 'python',
    python3: 'python',
    text: 'plaintext',
    txt: 'plaintext',
};

const LANGUAGE_LABELS: Record<string, string> = {
    c: 'C',
    cpp: 'C++',
    pascal: 'Pascal',
    plaintext: 'Plain text',
    python: 'Python',
};

const source = computed(() => props.code ?? '');

const languageKey = computed(() => {
    const raw = (props.language ?? 'plaintext').toLowerCase();
    const normalized = LANGUAGE_ALIASES[raw] ?? raw;
    return hljs.getLanguage(normalized) ? normalized : 'plaintext';
});

const languageLabel = computed(() => LANGUAGE_LABELS[languageKey.value] ?? languageKey.value);

const html = computed(() =>
    hljs.highlight(source.value, { language: languageKey.value, ignoreIllegals: true }).value,
);

const lineCount = computed(() => (source.value ? source.value.split('\n').length : 0));

const copied = ref(false);
let copiedTimer: ReturnType<typeof setTimeout> | undefined;

function legacyCopy(text: string): void {
    const area = document.createElement('textarea');
    area.value = text;
    area.setAttribute('readonly', '');
    area.style.position = 'fixed';
    area.style.top = '-9999px';
    area.style.opacity = '0';
    document.body.appendChild(area);
    area.select();
    try {
        document.execCommand('copy');
    } finally {
        document.body.removeChild(area);
    }
}

async function copyCode(): Promise<void> {
    if (!source.value) return;
    try {
        if (navigator.clipboard?.writeText) {
            await navigator.clipboard.writeText(source.value);
        } else {
            legacyCopy(source.value);
        }
        copied.value = true;
        if (copiedTimer) clearTimeout(copiedTimer);
        copiedTimer = setTimeout(() => {
            copied.value = false;
        }, 1800);
    } catch {
        copied.value = false;
    }
}

onBeforeUnmount(() => {
    if (copiedTimer) clearTimeout(copiedTimer);
});
</script>

<template>
    <figure class="cogs-codeblock">
        <figcaption class="cogs-codeblock-bar">
            <span class="cogs-codeblock-lang">{{ languageLabel }}</span>
            <button
                v-if="source"
                type="button"
                class="cogs-codeblock-copy"
                :class="{ 'is-copied': copied }"
                :aria-label="copied ? '代码已复制' : '复制代码'"
                @click="copyCode"
            >
                <Icon :name="copied ? 'check' : 'copy'" :size="13" />
                <span>{{ copied ? '已复制' : '复制' }}</span>
            </button>
        </figcaption>
        <div
            class="cogs-codeblock-body"
            role="group"
            tabindex="0"
            :aria-label="`源代码（${languageLabel}），可横向滚动`"
        >
            <div v-if="showLineNumbers && lineCount" class="cogs-codeblock-gutter" aria-hidden="true">
                <span v-for="line in lineCount" :key="line" />
            </div>
            <pre class="cogs-codeblock-pre"><code v-html="html" /></pre>
        </div>
        <span class="sr-only" role="status">{{ copied ? '代码已复制到剪贴板' : '' }}</span>
    </figure>
</template>

<style scoped>
.cogs-codeblock {
    display: flex;
    flex-direction: column;
    margin: 0;
    overflow: hidden;
    border: 1px solid var(--cogs-line);
    border-radius: var(--cogs-radius-md);
    background: var(--cogs-surface-2);
}

.cogs-codeblock-bar {
    display: flex;
    min-height: 32px;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    border-bottom: 1px solid var(--cogs-line);
    padding: 4px 6px 4px 12px;
}

.cogs-codeblock-lang {
    color: var(--cogs-muted);
    font-family: var(--font-mono);
    font-size: 11px;
    font-weight: 500;
    letter-spacing: 0.08em;
    text-transform: uppercase;
}

.cogs-codeblock-copy {
    display: inline-flex;
    height: 28px;
    align-items: center;
    gap: 6px;
    border-radius: var(--cogs-radius-sm);
    padding: 0 8px;
    color: var(--cogs-muted);
    font-size: 12px;
    line-height: 1;
    transition:
        background-color var(--cogs-duration-fast) var(--cogs-ease),
        color var(--cogs-duration-fast) var(--cogs-ease);
}

.cogs-codeblock-copy:hover {
    background: var(--cogs-surface-3);
    color: var(--cogs-ink);
}

.cogs-codeblock-copy:active {
    transform: translateY(1px);
}

.cogs-codeblock-copy.is-copied {
    color: var(--cogs-success);
}

.cogs-codeblock-body {
    display: flex;
    align-items: stretch;
    overflow-x: auto;
    background: var(--cogs-surface-2);
}

.cogs-codeblock-gutter {
    position: sticky;
    left: 0;
    z-index: 1;
    flex: none;
    counter-reset: cogs-code-line;
    border-right: 1px solid var(--cogs-line);
    background: var(--cogs-surface-3);
    padding: 10px 0;
    user-select: none;
}

.cogs-codeblock-gutter span {
    display: block;
    min-width: 40px;
    padding: 0 10px;
    color: var(--cogs-faint);
    font-family: var(--font-mono);
    font-size: 12.5px;
    font-variant-numeric: tabular-nums;
    line-height: 1.7;
    text-align: right;
}

.cogs-codeblock-gutter span::before {
    content: counter(cogs-code-line);
    counter-increment: cogs-code-line;
}

.cogs-codeblock-pre {
    flex: none;
    width: max-content;
    min-width: 100%;
    margin: 0;
    padding: 10px 14px;
    color: var(--cogs-ink);
    font-family: var(--font-mono);
    font-size: 12.5px;
    line-height: 1.7;
    tab-size: 4;
    white-space: pre;
}

.cogs-codeblock-pre code {
    border: 0;
    background: transparent;
    padding: 0;
    color: inherit;
    font-family: inherit;
    font-size: inherit;
}

/* highlight.js token → COGS 语义 token（亮/暗主题自动跟随） */
.cogs-codeblock :deep(.hljs-comment),
.cogs-codeblock :deep(.hljs-quote) {
    color: var(--cogs-muted);
}

.cogs-codeblock :deep(.hljs-keyword),
.cogs-codeblock :deep(.hljs-selector-tag),
.cogs-codeblock :deep(.hljs-built_in),
.cogs-codeblock :deep(.hljs-doctag) {
    color: var(--cogs-accent);
}

.cogs-codeblock :deep(.hljs-type),
.cogs-codeblock :deep(.hljs-selector-id),
.cogs-codeblock :deep(.hljs-selector-class) {
    color: var(--cogs-info);
}

.cogs-codeblock :deep(.hljs-title),
.cogs-codeblock :deep(.hljs-title.function_),
.cogs-codeblock :deep(.hljs-section),
.cogs-codeblock :deep(.hljs-name) {
    color: var(--cogs-accent-hover);
}

.cogs-codeblock :deep(.hljs-string),
.cogs-codeblock :deep(.hljs-regexp),
.cogs-codeblock :deep(.hljs-addition) {
    color: var(--cogs-success);
}

.cogs-codeblock :deep(.hljs-number),
.cogs-codeblock :deep(.hljs-literal),
.cogs-codeblock :deep(.hljs-symbol),
.cogs-codeblock :deep(.hljs-bullet) {
    color: var(--cogs-warn);
}

.cogs-codeblock :deep(.hljs-attr),
.cogs-codeblock :deep(.hljs-attribute),
.cogs-codeblock :deep(.hljs-property),
.cogs-codeblock :deep(.hljs-template-variable) {
    color: var(--cogs-info);
}

.cogs-codeblock :deep(.hljs-variable),
.cogs-codeblock :deep(.hljs-params),
.cogs-codeblock :deep(.hljs-subst) {
    color: var(--cogs-ink);
}

.cogs-codeblock :deep(.hljs-meta),
.cogs-codeblock :deep(.hljs-meta .hljs-keyword) {
    color: var(--cogs-muted);
}

.cogs-codeblock :deep(.hljs-punctuation),
.cogs-codeblock :deep(.hljs-operator),
.cogs-codeblock :deep(.hljs-tag) {
    color: var(--cogs-muted);
}

.cogs-codeblock :deep(.hljs-deletion) {
    color: var(--cogs-danger);
}

.cogs-codeblock :deep(.hljs-link),
.cogs-codeblock :deep(.hljs-url) {
    color: var(--cogs-info);
    text-decoration: underline;
}
</style>
