<script setup lang="ts">
import { nextTick, ref, watch } from 'vue';
import MarkdownView from './MarkdownView.vue';

type ViewMode = 'edit' | 'split' | 'preview';

type ToolbarAction = {
    key: string;
    label: string;
    labelClass?: string;
    title: string;
    run: () => void;
};

const props = withDefaults(
    defineProps<{
        modelValue: string;
        name?: string;
        rows?: number;
        placeholder?: string;
    }>(),
    { rows: 14 },
);

const emit = defineEmits<{ 'update:modelValue': [value: string] }>();

const textarea = ref<HTMLTextAreaElement | null>(null);
const text = ref(props.modelValue ?? '');

function initialMode(): ViewMode {
    if (typeof window === 'undefined') return 'edit';

    return window.matchMedia('(min-width: 1024px)').matches ? 'split' : 'edit';
}

const mode = ref<ViewMode>(initialMode());

const modes: { value: ViewMode; label: string }[] = [
    { value: 'edit', label: '编辑' },
    { value: 'split', label: '分栏' },
    { value: 'preview', label: '预览' },
];

watch(
    () => props.modelValue,
    (value) => {
        const next = value ?? '';
        if (next !== text.value) text.value = next;
    },
);

function commit(next: string, selectionStart: number, selectionEnd = selectionStart) {
    text.value = next;
    emit('update:modelValue', next);

    void nextTick(() => {
        const el = textarea.value;
        if (!el) return;

        el.focus();
        el.setSelectionRange(selectionStart, selectionEnd);
    });
}

function onInput(event: Event) {
    const target = event.target as HTMLTextAreaElement;
    text.value = target.value;
    emit('update:modelValue', text.value);
}

function wrapSelection(prefix: string, suffix: string, placeholder: string) {
    const el = textarea.value;
    if (!el) return;

    const value = text.value;
    const start = el.selectionStart;
    const end = el.selectionEnd;
    const inner = value.slice(start, end) || placeholder;
    const next = value.slice(0, start) + prefix + inner + suffix + value.slice(end);
    const innerStart = start + prefix.length;

    commit(next, innerStart, innerStart + inner.length);
}

function toggleLinePrefix(prefix: string) {
    const el = textarea.value;
    if (!el) return;

    const value = text.value;
    const start = el.selectionStart;
    const end = el.selectionEnd;
    const lineStart = value.lastIndexOf('\n', Math.max(0, start - 1)) + 1;
    let lineEnd = value.indexOf('\n', end);
    if (lineEnd === -1) lineEnd = value.length;

    const block = value.slice(lineStart, lineEnd);
    const lines = block.split('\n');
    const targets = lines.filter((line) => line.trim() !== '');
    const allPrefixed = targets.length > 0 && targets.every((line) => line.startsWith(prefix));

    const nextBlock = lines
        .map((line) => {
            if (line.trim() === '') return line;

            return allPrefixed ? line.slice(prefix.length) : prefix + line;
        })
        .join('\n');

    const next = value.slice(0, lineStart) + nextBlock + value.slice(lineEnd);
    const delta = nextBlock.length - block.length;

    commit(
        next,
        Math.max(lineStart, start + (allPrefixed ? -prefix.length : prefix.length)),
        Math.max(0, end + delta),
    );
}

function insertCodeBlock() {
    const el = textarea.value;
    if (!el) return;

    const value = text.value;
    const start = el.selectionStart;
    const end = el.selectionEnd;
    const selected = value.slice(start, end);
    const fence = '```';
    const leading = start > 0 && value[start - 1] !== '\n' ? '\n' : '';
    const trailing = end < value.length && value[end] !== '\n' ? '\n' : '';
    const block = leading + fence + '\n' + selected + '\n' + fence + trailing;
    const next = value.slice(0, start) + block + value.slice(end);

    commit(next, start + leading.length + fence.length + 1 + selected.length);
}

function insertLink() {
    const el = textarea.value;
    if (!el) return;

    const value = text.value;
    const start = el.selectionStart;
    const end = el.selectionEnd;
    const label = value.slice(start, end) || '链接文字';
    const insert = '[' + label + '](url)';
    const next = value.slice(0, start) + insert + value.slice(end);
    const urlStart = start + label.length + 3;

    commit(next, urlStart, urlStart + 3);
}

function insertIndent() {
    const el = textarea.value;
    if (!el) return;

    const value = text.value;
    const start = el.selectionStart;
    const end = el.selectionEnd;

    if (start === end) {
        commit(value.slice(0, start) + '    ' + value.slice(end), start + 4);
        return;
    }

    const lineStart = value.lastIndexOf('\n', Math.max(0, start - 1)) + 1;
    let lineEnd = value.indexOf('\n', end);
    if (lineEnd === -1) lineEnd = value.length;

    const block = value.slice(lineStart, lineEnd);
    const nextBlock = block
        .split('\n')
        .map((line) => (line === '' ? line : '    ' + line))
        .join('\n');
    const next = value.slice(0, lineStart) + nextBlock + value.slice(lineEnd);

    commit(next, start + 4, end + (nextBlock.length - block.length));
}

function outdent() {
    const el = textarea.value;
    if (!el) return;

    const value = text.value;
    const start = el.selectionStart;
    const lineStart = value.lastIndexOf('\n', Math.max(0, start - 1)) + 1;
    const spaces = /^ {1,4}/.exec(value.slice(lineStart));
    if (!spaces) return;

    const count = spaces[0].length;
    const next = value.slice(0, lineStart) + value.slice(lineStart + count);

    commit(next, Math.max(lineStart, start - count));
}

function onKeydown(event: KeyboardEvent) {
    if (event.isComposing) return;

    const mod = event.ctrlKey || event.metaKey;

    if (mod && !event.altKey && !event.shiftKey) {
        const key = event.key.toLowerCase();

        if (key === 'b') {
            event.preventDefault();
            wrapSelection('**', '**', '粗体');
            return;
        }

        if (key === 'i') {
            event.preventDefault();
            wrapSelection('*', '*', '斜体');
            return;
        }

        if (key === 'k') {
            event.preventDefault();
            insertLink();
            return;
        }
    }

    if (event.key === 'Tab' && !mod && !event.altKey) {
        event.preventDefault();
        if (event.shiftKey) outdent();
        else insertIndent();
    }
}

const actions: ToolbarAction[] = [
    {
        key: 'bold',
        label: 'B',
        labelClass: 'font-bold',
        title: '加粗（Ctrl/⌘+B）',
        run: () => wrapSelection('**', '**', '粗体'),
    },
    {
        key: 'italic',
        label: 'I',
        labelClass: 'italic',
        title: '斜体（Ctrl/⌘+I）',
        run: () => wrapSelection('*', '*', '斜体'),
    },
    {
        key: 'inline-code',
        label: '<>',
        labelClass: 'font-mono',
        title: '行内代码',
        run: () => wrapSelection('`', '`', '代码'),
    },
    {
        key: 'code-block',
        label: '{ }',
        labelClass: 'font-mono',
        title: '代码块',
        run: insertCodeBlock,
    },
    {
        key: 'heading',
        label: 'H2',
        labelClass: 'text-[11px]',
        title: '标题',
        run: () => toggleLinePrefix('## '),
    },
    {
        key: 'bullet-list',
        label: '•',
        title: '无序列表',
        run: () => toggleLinePrefix('- '),
    },
    {
        key: 'ordered-list',
        label: '1.',
        labelClass: 'text-[11px]',
        title: '有序列表',
        run: () => toggleLinePrefix('1. '),
    },
    {
        key: 'quote',
        label: '>',
        labelClass: 'font-mono',
        title: '引用',
        run: () => toggleLinePrefix('> '),
    },
    {
        key: 'link',
        label: '链接',
        labelClass: 'text-[11px]',
        title: '插入链接（Ctrl/⌘+K）',
        run: insertLink,
    },
    {
        key: 'formula',
        label: 'Σ',
        title: '插入公式（$…$）',
        run: () => wrapSelection('$', '$', 'E=mc^2'),
    },
];
</script>

<template>
    <div class="w-full overflow-hidden rounded-cogs border border-line bg-surface text-ink">
        <div class="flex flex-wrap items-center gap-1 border-b border-line bg-surface-2 px-2 py-1.5">
            <div class="flex flex-wrap items-center gap-0.5" role="toolbar" aria-label="Markdown 工具栏">
                <button
                    v-for="action in actions"
                    :key="action.key"
                    type="button"
                    class="inline-flex h-7 min-w-7 items-center justify-center rounded-cogs-sm px-1.5 text-[12px] font-medium text-muted transition-colors hover:bg-surface-3 hover:text-ink"
                    :aria-label="action.title"
                    :title="action.title"
                    @mousedown.prevent
                    @click="action.run"
                >
                    <span :class="action.labelClass">{{ action.label }}</span>
                </button>
            </div>

            <div
                class="ml-auto flex items-center gap-0.5 rounded-cogs-sm border border-line bg-surface p-0.5"
                role="group"
                aria-label="视图模式"
            >
                <button
                    v-for="option in modes"
                    :key="option.value"
                    type="button"
                    class="h-6 rounded-cogs-sm px-2 text-[11px] font-medium transition-colors"
                    :class="mode === option.value ? 'bg-accent-soft text-accent' : 'text-muted hover:text-ink'"
                    :aria-pressed="mode === option.value"
                    @click="mode = option.value"
                >
                    {{ option.label }}
                </button>
            </div>
        </div>

        <div class="grid grid-cols-1" :class="mode === 'split' ? 'lg:grid-cols-2' : ''">
            <textarea
                v-show="mode !== 'preview'"
                ref="textarea"
                :rows="rows"
                :value="text"
                :placeholder="placeholder"
                class="block min-h-[12rem] w-full resize-y rounded-none border-0 bg-transparent p-3 font-mono text-[13px] leading-relaxed text-ink shadow-none focus:shadow-none"
                spellcheck="false"
                @input="onInput"
                @keydown="onKeydown"
            />

            <div
                v-show="mode !== 'edit'"
                class="min-h-[10rem] overflow-auto bg-surface p-3"
                :class="mode === 'split' ? 'border-t border-line lg:border-t-0 lg:border-l' : ''"
            >
                <MarkdownView :source="text" class="max-w-none text-[14px]" />
            </div>
        </div>

        <div class="flex items-center justify-between gap-2 border-t border-line px-3 py-1.5 text-[11px] text-faint">
            <span>Markdown</span>
            <span class="tnum">{{ text.length }} 字符</span>
        </div>

        <input v-if="name" type="hidden" :name="name" :value="text" />
    </div>
</template>
