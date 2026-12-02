<script setup lang="ts">
import { computed } from 'vue';
import Icon from './Icon.vue';

const props = withDefaults(
    defineProps<{
        variant?: 'primary' | 'secondary' | 'ghost' | 'danger' | 'link';
        size?: 'sm' | 'md' | 'lg' | 'icon';
        type?: 'button' | 'submit' | 'reset';
        disabled?: boolean;
        loading?: boolean;
        block?: boolean;
        icon?: string;
    }>(),
    { variant: 'secondary', size: 'md', type: 'button' },
);

const emit = defineEmits<{ click: [event: MouseEvent] }>();

const classes = computed(() => [
    'btn',
    `btn-${props.variant}`,
    props.size !== 'md' ? `btn-${props.size}` : '',
    props.block ? 'w-full' : '',
]);

function onClick(event: MouseEvent) {
    if (props.disabled || props.loading) {
        event.preventDefault();
        event.stopPropagation();
        return;
    }
    emit('click', event);
}
</script>

<template>
    <button
        :type="type"
        :class="classes"
        :disabled="disabled || loading"
        :aria-busy="loading || undefined"
        @click="onClick"
    >
        <Icon v-if="loading" name="loader" :size="15" class="btn-spinner" />
        <Icon v-else-if="icon" :name="icon" :size="15" />
        <slot />
    </button>
</template>
