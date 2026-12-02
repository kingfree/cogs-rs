<script setup lang="ts">
import { computed, onBeforeUnmount, watch } from 'vue';
import Icon from './Icon.vue';

const props = withDefaults(
    defineProps<{
        open: boolean;
        message: string;
        variant?: 'info' | 'success' | 'warn' | 'danger';
        duration?: number;
    }>(),
    { variant: 'success', duration: 4000 },
);

const emit = defineEmits<{
    'update:open': [value: boolean];
    close: [];
}>();

const icons = {
    info: 'info',
    success: 'check-circle',
    warn: 'alert-triangle',
    danger: 'x-circle',
} as const;

const iconName = computed(() => icons[props.variant]);
let timer: ReturnType<typeof setTimeout> | undefined;

function clearTimer() {
    if (timer) {
        clearTimeout(timer);
        timer = undefined;
    }
}

function close() {
    clearTimer();
    emit('update:open', false);
    emit('close');
}

watch(
    () => [props.open, props.message, props.variant] as const,
    ([open]) => {
        clearTimer();
        if (!open) return;
        if (props.duration > 0) timer = setTimeout(close, props.duration);
    },
    { immediate: true },
);

onBeforeUnmount(clearTimer);
</script>

<template>
    <Teleport to="body">
        <div class="toast-stack">
            <Transition name="toast">
                <div
                    v-if="open && message"
                    :class="['toast', `toast-${variant}`]"
                    role="status"
                    aria-live="polite"
                    aria-atomic="true"
                >
                    <Icon :name="iconName" :size="16" class="toast-icon" />
                    <p class="min-w-0 flex-1">{{ message }}</p>
                    <button type="button" class="toast-close" aria-label="关闭通知" @click="close">
                        <Icon name="x" :size="13" />
                    </button>
                </div>
            </Transition>
        </div>
    </Teleport>
</template>
