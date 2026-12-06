<script setup lang="ts">
import { nextTick, ref, watch } from 'vue';
import MarkdownView from './MarkdownView.vue';

type ViewMode = 'edit' | 'split' | 'preview';

type ToolbarAction = { label: string; labelClass?: string; title: string; run: () => void };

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

/** 当前选区；编辑器还没挂载时返回 null，调用方直接放弃这次操作。 */
function selection() {
    const el = textarea.value;
    if (!el) return null;
    return { value: text.value, start: el.selectionStart, end: el.selectionEnd };
}

function wrapSelection(prefix: string, suffix: string, placeholder: string) {
    const sel = selection();
    if (!sel) return;

    const { value, start, end } = sel;
    const inner = value.slice(start, end) || placeholder;
    const innerStart = start + prefix.length;

    commit(value.slice(0, start) + prefix + inner + suffix + value.slice(end), innerStart, innerStart + inner.length);
}

function toggleLinePrefix(prefix: string) {
    const sel = selection();
    if (!sel) return;

    const { value, start, end } = sel;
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

    commit(next, Math.max(lineStart, start + (allPrefixed ? -prefix.length : prefix.length)), Math.max(0, end + delta));
}

function insertCodeBlock() {
    const sel = selection();
    if (!sel) return;

    const { value, start, end } = sel;
    const selected = value.slice(start, end);
    const fence = '```';
    const leading = start > 0 && value[start - 1] !== '\n' ? '\n' : '';
    const trailing = end < value.length && value[end] !== '\n' ? '\n' : '';
    const next = value.slice(0, start) + leading + fence + '\n' + selected + '\n' + fence + trailing + value.slice(end);

    commit(next, start + leading.length + fence.length + 1 + selected.length);
}

function insertLink() {
    const sel = selection();
    if (!sel) return;

    const { value, start, end } = sel;
    const label = value.slice(start, end) || '链接文字';
    const next = value.slice(0, start) + '[' + label + '](url)' + value.slice(end);
    const urlStart = start + label.length + 3;

    commit(next, urlStart, urlStart + 3);
}

function insertIndent() {
    const sel = selection();
    if (!sel) return;

    const { value, start, end } = sel;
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
    const sel = selection();
    if (!sel) return;

    const { value, start } = sel;
    const lineStart = value.lastIndexOf('\n', Math.max(0, start - 1)) + 1;
    const spaces = /^ {1,4}/.exec(value.slice(lineStart));
    if (!spaces) return;

    const count = spaces[0].length;
    commit(value.slice(0, lineStart) + value.slice(lineStart + count), Math.max(lineStart, start - count));
}

const shortcuts: Record<string, () => void> = {
    b: () => wrapSelection('**', '**', '粗体'),
    i: () => wrapSelection('*', '*', '斜体'),
    k: insertLink,
};

function onKeydown(event: KeyboardEvent) {
    if (event.isComposing) return;

    const mod = event.ctrlKey || event.metaKey;

    if (mod && !event.altKey && !event.shiftKey) {
        const run = shortcuts[event.key.toLowerCase()];
        if (run) {
            event.preventDefault();
            run();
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
    { label: 'B', labelClass: 'font-bold', title: '加粗（Ctrl/⌘+B）', run: () => wrapSelection('**', '**', '粗体') },
    { label: 'I', labelClass: 'italic', title: '斜体（Ctrl/⌘+I）', run: () => wrapSelection('*', '*', '斜体') },
    { label: '<>', labelClass: 'font-mono', title: '行内代码', run: () => wrapSelection('`', '`', '代码') },
    { label: '{ }', labelClass: 'font-mono', title: '代码块', run: insertCodeBlock },
    { label: 'H2', labelClass: 'text-[11px]', title: '标题', run: () => toggleLinePrefix('## ') },
    { label: '•', title: '无序列表', run: () => toggleLinePrefix('- ') },
    { label: '1.', labelClass: 'text-[11px]', title: '有序列表', run: () => toggleLinePrefix('1. ') },
    { label: '>', labelClass: 'font-mono', title: '引用', run: () => toggleLinePrefix('> ') },
    { label: '链接', labelClass: 'text-[11px]', title: '插入链接（Ctrl/⌘+K）', run: insertLink },
    { label: 'Σ', title: '插入公式（$…$）', run: () => wrapSelection('$', '$', 'E=mc^2') },
];
</script>

<template>
    <div class="w-full overflow-hidden rounded-cogs border border-line bg-surface text-ink">
        <div class="flex flex-wrap items-center gap-1 border-b border-line bg-surface-2 px-2 py-1.5">
            <div class="flex flex-wrap items-center gap-0.5" role="toolbar" aria-label="Markdown 工具栏">
                <button
                    v-for="action in actions"
                    :key="action.label"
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
