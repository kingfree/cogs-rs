<script setup lang="ts">
withDefaults(
    defineProps<{
        title?: string;
        description?: string;
        padding?: 'none' | 'sm' | 'md';
        as?: string;
    }>(),
    { padding: 'md', as: 'section' },
);
</script>

<template>
    <component :is="as" class="card">
        <div v-if="title || description || $slots.header || $slots.actions" class="card-header">
            <div class="min-w-0">
                <slot name="header">
                    <h2 v-if="title" class="card-title">{{ title }}</h2>
                    <p v-if="description" class="card-desc">{{ description }}</p>
                </slot>
            </div>
            <div v-if="$slots.actions" class="card-actions">
                <slot name="actions" />
            </div>
        </div>
        <div class="card-body" :class="padding === 'none' ? 'p-0' : padding === 'sm' ? 'p-3' : ''">
            <slot />
        </div>
        <div v-if="$slots.footer" class="card-footer">
            <slot name="footer" />
        </div>
    </component>
</template>
