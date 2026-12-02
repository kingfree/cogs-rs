<script setup lang="ts">
import { computed, ref } from 'vue';
import Icon from './Icon.vue';

const props = withDefaults(
    defineProps<{
        variant?: 'info' | 'success' | 'warn' | 'danger';
        title?: string;
        dismissible?: boolean;
        icon?: string;
    }>(),
    { variant: 'info', dismissible: false },
);

const emit = defineEmits<{ dismiss: [] }>();
const visible = ref(true);
defineOptions({ inheritAttrs: false });

const defaultIcons = {
    info: 'info',
    success: 'check-circle',
    warn: 'alert-triangle',
    danger: 'x-circle',
} as const;

const iconName = computed(() => props.icon ?? defaultIcons[props.variant]);
const role = computed(() => (props.variant === 'danger' ? 'alert' : 'status'));
</script>

<template>
    <Transition name="alert" appear @after-leave="emit('dismiss')">
        <div v-if="visible" v-bind="$attrs" :class="['alert', `alert-${variant}`]" :role="role">
            <Icon :name="iconName" :size="16" class="alert-icon" />
            <div class="alert-body">
                <p v-if="title" class="alert-title">{{ title }}</p>
                <div><slot /></div>
            </div>
            <button v-if="dismissible" type="button" class="alert-close" aria-label="关闭提示" @click="visible = false">
                <Icon name="x" :size="14" />
            </button>
        </div>
    </Transition>
</template>
