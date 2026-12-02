<script setup lang="ts">
import { Compartment, EditorState, type Extension } from '@codemirror/state';
import {
    EditorView,
    drawSelection,
    highlightActiveLine,
    highlightActiveLineGutter,
    highlightSpecialChars,
    keymap,
    lineNumbers,
    placeholder as placeholderExtension,
} from '@codemirror/view';
import { defaultKeymap, history, historyKeymap, indentWithTab } from '@codemirror/commands';
import {
    HighlightStyle,
    StreamLanguage,
    bracketMatching,
    indentOnInput,
    indentUnit,
    syntaxHighlighting,
} from '@codemirror/language';
import { cpp } from '@codemirror/lang-cpp';
import { python } from '@codemirror/lang-python';
import { pascal } from '@codemirror/legacy-modes/mode/pascal';
import { tags } from '@lezer/highlight';
import { computed, inject, onBeforeUnmount, onMounted, ref, useAttrs, watch } from 'vue';
import { fieldContextKey } from './ui/field';

const props = withDefaults(
    defineProps<{
        modelValue?: string;
        language?: string;
        name?: string;
        height?: string;
        readonly?: boolean;
        placeholder?: string;
    }>(),
    { modelValue: '', language: 'plaintext', height: '320px', readonly: false },
);

const emit = defineEmits<{ 'update:modelValue': [value: string] }>();

const attrs = useAttrs();
const field = inject(fieldContextKey, null);
const invalid = computed(() => Boolean(field?.invalid.value));
const required = computed(() => Boolean(field?.required.value));

const root = ref<HTMLDivElement | null>(null);
const host = ref<HTMLDivElement | null>(null);
const labelId = ref<string | undefined>(undefined);
let view: EditorView | null = null;
let fieldLabel: HTMLLabelElement | null = null;

const languageCompartment = new Compartment();
const configCompartment = new Compartment();
const placeholderCompartment = new Compartment();

/** 代码高亮配色：全部走语义 token，`html[data-style='dark']` 切换时自动跟随。 */
const codeHighlight = HighlightStyle.define([
    {
        tag: [tags.keyword, tags.controlKeyword, tags.operatorKeyword, tags.definitionKeyword, tags.moduleKeyword],
        color: 'var(--cogs-accent)',
    },
    { tag: [tags.typeName, tags.className, tags.namespace, tags.tagName], color: 'var(--cogs-info)' },
    { tag: [tags.function(tags.variableName), tags.macroName], color: 'var(--cogs-accent-hover)' },
    { tag: tags.definition(tags.function(tags.variableName)), color: 'var(--cogs-accent-hover)' },
    { tag: [tags.string, tags.regexp, tags.escape, tags.character], color: 'var(--cogs-success)' },
    {
        tag: [tags.number, tags.integer, tags.float, tags.bool, tags.null, tags.atom, tags.unit],
        color: 'var(--cogs-warn)',
    },
    { tag: [tags.comment, tags.lineComment, tags.blockComment, tags.docComment], color: 'var(--cogs-muted)' },
    { tag: [tags.meta, tags.annotation, tags.processingInstruction, tags.documentMeta], color: 'var(--cogs-muted)' },
    { tag: [tags.propertyName, tags.attributeName, tags.attributeValue], color: 'var(--cogs-info)' },
    {
        tag: [tags.operator, tags.derefOperator, tags.arithmeticOperator, tags.logicOperator],
        color: 'var(--cogs-muted)',
    },
    { tag: [tags.link, tags.url], color: 'var(--cogs-info)' },
    { tag: tags.invalid, color: 'var(--cogs-danger)' },
]);

const cppLanguage = cpp();
const pythonLanguage = python();
const pascalLanguage = StreamLanguage.define(pascal);

function languageExtension(language: string | undefined): Extension {
    switch ((language ?? '').toLowerCase()) {
        case 'c':
        case 'cpp':
            return cppLanguage;
        case 'python':
            return pythonLanguage;
        case 'pascal':
            return pascalLanguage;
        default:
            return [];
    }
}

/** 把 Field 提供的 id / 描述 / 错误态接到 CodeMirror 的可编辑区域上。 */
function contentAttributes(): Record<string, string> {
    const attributes: Record<string, string> = {
        spellcheck: 'false',
        autocapitalize: 'off',
        autocomplete: 'off',
        autocorrect: 'off',
    };
    const controlId = field?.controlId.value;
    if (controlId) attributes.id = controlId;
    if (labelId.value) attributes['aria-labelledby'] = labelId.value;
    const describedBy = field?.describedBy.value;
    if (describedBy) attributes['aria-describedby'] = describedBy;
    if (invalid.value) attributes['aria-invalid'] = 'true';
    if (required.value) attributes['aria-required'] = 'true';
    if (props.readonly) attributes['aria-readonly'] = 'true';
    const ariaLabel = attrs['aria-label'];
    if (!labelId.value && typeof ariaLabel === 'string' && ariaLabel) attributes['aria-label'] = ariaLabel;
    return attributes;
}

function configExtensions(): Extension {
    return [EditorState.readOnly.of(props.readonly), EditorView.contentAttributes.of(contentAttributes())];
}

/** Field 的可见 label 通过 aria-labelledby 关联到编辑器，保证有可访问名称。 */
function focusEditor(): void {
    view?.focus();
}

function syncFieldLabel(): void {
    const label = root.value?.closest('.field')?.querySelector<HTMLLabelElement>('.field-label') ?? null;
    if (fieldLabel !== label) {
        fieldLabel?.removeEventListener('click', focusEditor);
        fieldLabel = label;
        fieldLabel?.addEventListener('click', focusEditor);
    }
    if (!label) {
        labelId.value = undefined;
        return;
    }
    if (!label.id) label.id = `${field?.controlId.value ?? 'cogs-code'}-label`;
    labelId.value = label.id;
}

onMounted(() => {
    syncFieldLabel();
    if (!host.value) return;
    view = new EditorView({
        state: EditorState.create({
            doc: props.modelValue,
            extensions: [
                lineNumbers(),
                highlightActiveLineGutter(),
                highlightActiveLine(),
                highlightSpecialChars(),
                history(),
                drawSelection(),
                bracketMatching(),
                indentOnInput(),
                indentUnit.of('    '),
                EditorState.tabSize.of(4),
                keymap.of([...defaultKeymap, ...historyKeymap, indentWithTab]),
                syntaxHighlighting(codeHighlight),
                languageCompartment.of(languageExtension(props.language)),
                configCompartment.of(configExtensions()),
                placeholderCompartment.of(props.placeholder ? placeholderExtension(props.placeholder) : []),
                EditorView.updateListener.of((update) => {
                    if (update.docChanged) emit('update:modelValue', update.state.doc.toString());
                }),
            ],
        }),
        parent: host.value,
    });
});

watch(
    () => props.modelValue,
    (value) => {
        if (!view || value === view.state.doc.toString()) return;
        view.dispatch({ changes: { from: 0, to: view.state.doc.length, insert: value } });
    },
);

watch(
    () => props.language,
    (language) => {
        view?.dispatch({ effects: languageCompartment.reconfigure(languageExtension(language)) });
    },
);

watch(
    () => props.placeholder,
    (value) => {
        view?.dispatch({ effects: placeholderCompartment.reconfigure(value ? placeholderExtension(value) : []) });
    },
);

watch(
    () => [props.readonly, invalid.value, required.value, field?.describedBy.value],
    () => {
        view?.dispatch({ effects: configCompartment.reconfigure(configExtensions()) });
    },
);

onBeforeUnmount(() => {
    fieldLabel?.removeEventListener('click', focusEditor);
    fieldLabel = null;
    view?.destroy();
    view = null;
});
</script>

<template>
    <div
        ref="root"
        class="cogs-code-editor"
        :class="{ 'is-invalid': invalid, 'is-readonly': readonly }"
        :style="{ height }"
    >
        <div ref="host" class="cogs-code-editor-host" />
        <input v-if="name && !readonly" type="hidden" :name="name" :value="modelValue" />
    </div>
</template>

<style scoped>
.cogs-code-editor {
    position: relative;
    overflow: hidden;
    border: 1px solid var(--cogs-line-strong);
    border-radius: var(--cogs-radius-md);
    background: var(--cogs-surface-2);
    color: var(--cogs-ink);
    transition:
        border-color var(--cogs-duration-fast) var(--cogs-ease),
        box-shadow var(--cogs-duration-fast) var(--cogs-ease);
}

.cogs-code-editor:hover {
    border-color: color-mix(in srgb, var(--cogs-line-strong) 55%, var(--cogs-ink));
}

.cogs-code-editor:focus-within {
    border-color: var(--cogs-accent);
    box-shadow: 0 0 0 3px var(--cogs-ring);
}

.cogs-code-editor.is-invalid {
    border-color: var(--cogs-danger);
}

.cogs-code-editor.is-invalid:focus-within {
    box-shadow: 0 0 0 3px color-mix(in srgb, var(--cogs-danger) 18%, transparent);
}

.cogs-code-editor.is-readonly {
    background: var(--cogs-surface);
}

.cogs-code-editor-host {
    height: 100%;
}

.cogs-code-editor :deep(.cm-editor) {
    height: 100%;
    background: transparent;
    color: var(--cogs-ink);
    font-family: var(--font-mono);
    font-size: 13px;
    line-height: 1.7;
}

.cogs-code-editor :deep(.cm-editor.cm-focused) {
    outline: none;
}

.cogs-code-editor :deep(.cm-scroller) {
    overflow: auto;
    font-family: var(--font-mono);
    line-height: 1.7;
}

.cogs-code-editor :deep(.cm-editor .cm-content) {
    padding: 10px 0;
    caret-color: var(--cogs-accent);
}

.cogs-code-editor :deep(.cm-editor .cm-content:focus),
.cogs-code-editor :deep(.cm-editor .cm-content:focus-visible) {
    outline: none;
}

.cogs-code-editor :deep(.cm-editor .cm-line) {
    padding: 0 12px;
}

.cogs-code-editor :deep(.cm-editor .cm-gutters) {
    border-right: 1px solid var(--cogs-line);
    background: var(--cogs-surface-3);
    color: var(--cogs-faint);
}

.cogs-code-editor :deep(.cm-editor .cm-lineNumbers .cm-gutterElement) {
    min-width: 40px;
    padding: 0 10px 0 14px;
}

.cogs-code-editor :deep(.cm-editor .cm-activeLine) {
    background: color-mix(in srgb, var(--cogs-accent) 6%, transparent);
}

.cogs-code-editor :deep(.cm-editor .cm-activeLineGutter) {
    background: color-mix(in srgb, var(--cogs-accent) 10%, transparent);
    color: var(--cogs-accent);
}

.cogs-code-editor :deep(.cm-editor .cm-selectionBackground),
.cogs-code-editor :deep(.cm-editor.cm-focused > .cm-scroller > .cm-selectionLayer .cm-selectionBackground) {
    background: color-mix(in srgb, var(--cogs-accent) 24%, transparent);
}

.cogs-code-editor :deep(.cm-editor .cm-cursor),
.cogs-code-editor :deep(.cm-editor .cm-dropCursor) {
    border-left-color: var(--cogs-accent);
}

.cogs-code-editor :deep(.cm-editor .cm-matchingBracket),
.cogs-code-editor :deep(.cm-editor.cm-focused .cm-matchingBracket) {
    background: var(--cogs-accent-soft);
    outline: 1px solid var(--cogs-accent-line);
}

.cogs-code-editor :deep(.cm-editor .cm-nonmatchingBracket),
.cogs-code-editor :deep(.cm-editor.cm-focused .cm-nonmatchingBracket) {
    background: var(--cogs-danger-soft);
    outline: 1px solid var(--cogs-danger);
}

.cogs-code-editor :deep(.cm-editor .cm-placeholder) {
    color: var(--cogs-faint);
}

.cogs-code-editor :deep(.cm-editor .cm-specialChar) {
    color: var(--cogs-faint);
}

.cogs-code-editor :deep(.cm-editor .cm-tooltip) {
    border: 1px solid var(--cogs-line);
    background: var(--cogs-surface);
    color: var(--cogs-ink);
}
</style>
