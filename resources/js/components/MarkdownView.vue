<script setup lang="ts">
import renderMathInElement from 'katex/contrib/auto-render';
import { computed, nextTick, onMounted, onUpdated, ref } from 'vue';
import { looksLikeHtml, renderLegacyHtml, renderMarkdown } from '../lib/markdown';

const props = defineProps<{
    source?: string | null;
}>();

const root = ref<HTMLElement | null>(null);

const isLegacy = computed(() => looksLikeHtml(props.source));

const html = computed(() => {
    const source = props.source ?? '';
    if (!source.trim()) return '';

    return isLegacy.value ? renderLegacyHtml(source) : renderMarkdown(source);
});

function typeset() {
    if (!root.value || !root.value.innerHTML) return;

    renderMathInElement(root.value, {
        delimiters: [
            { left: '$$', right: '$$', display: true },
            { left: '$', right: '$', display: false },
            { left: '\\(', right: '\\)', display: false },
            { left: '\\[', right: '\\]', display: true },
        ],
        throwOnError: false,
    });
}

onMounted(() => void nextTick(typeset));
onUpdated(() => void nextTick(typeset));
</script>

<template>
    <div ref="root" class="prose-cogs" v-html="html" />
</template>
