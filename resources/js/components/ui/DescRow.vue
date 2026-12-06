<script setup lang="ts">
withDefaults(
    defineProps<{
        label: string;
        gap?: '2' | '3';
        align?: 'center' | 'start';
        rowClass?: string;
        dtClass?: string;
        ddClass?: string;
    }>(),
    { gap: '3', align: 'center', dtClass: 'text-muted' },
);
</script>

<template>
    <div
        :class="
            rowClass ?? [
                'flex justify-between',
                align === 'start' ? 'items-start' : 'items-center',
                gap === '2' ? 'gap-2' : 'gap-3',
            ]
        "
    >
        <dt :class="dtClass">{{ label }}</dt>
        <dd :class="ddClass"><slot /></dd>
    </div>
</template>
