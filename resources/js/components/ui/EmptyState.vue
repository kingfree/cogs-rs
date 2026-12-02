<script setup lang="ts">
import Icon from './Icon.vue';

withDefaults(
    defineProps<{
        title?: string;
        description?: string;
        icon?: string;
        compact?: boolean;
    }>(),
    { title: '暂无内容', icon: 'inbox', compact: false },
);
</script>

<template>
    <div class="empty-state" :class="compact ? 'py-8' : ''">
        <span class="empty-icon">
            <Icon :name="icon" :size="18" />
        </span>
        <p class="empty-title">{{ title }}</p>
        <p v-if="description" class="empty-desc">{{ description }}</p>
        <div v-if="$slots.default" class="empty-actions">
            <slot />
        </div>
    </div>
</template>
