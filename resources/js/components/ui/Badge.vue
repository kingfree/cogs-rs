<script setup lang="ts">
withDefaults(
    defineProps<{
        variant?: 'neutral' | 'accent' | 'success' | 'warn' | 'danger' | 'info' | 'outline';
        size?: 'sm' | 'md';
        dot?: boolean;
    }>(),
    { variant: 'neutral', size: 'md', dot: false },
);
</script>

<template>
    <span :class="['badge', `badge-${variant}`, size === 'sm' ? 'badge-sm' : '']">
        <span v-if="dot" class="badge-dot" aria-hidden="true" />
        <slot />
    </span>
</template>
