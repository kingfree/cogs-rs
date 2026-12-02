<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, ref, useId, watch } from 'vue';
import Icon from './Icon.vue';

const props = withDefaults(
    defineProps<{
        modelValue: boolean;
        title?: string;
        description?: string;
        size?: 'sm' | 'md' | 'lg' | 'xl';
        closeOnEsc?: boolean;
        closeOnBackdrop?: boolean;
    }>(),
    { size: 'md', closeOnEsc: true, closeOnBackdrop: true },
);

const emit = defineEmits<{
    'update:modelValue': [value: boolean];
    close: [];
    opened: [];
    closed: [];
}>();

const uid = useId();
const titleId = computed(() => (props.title ? `dialog-title-${uid}` : undefined));
const descId = computed(() => (props.description ? `dialog-desc-${uid}` : undefined));
const panel = ref<HTMLElement | null>(null);
let previousFocus: HTMLElement | null = null;

function close() {
    emit('update:modelValue', false);
    emit('close');
}

function focusFirst() {
    const target = panel.value?.querySelector<HTMLElement>(
        '[data-autofocus], a[href], button:not([disabled]), input:not([disabled]), select:not([disabled]), textarea:not([disabled])',
    );
    if (target) target.focus();
    else panel.value?.focus();
}

function onKeydown(event: KeyboardEvent) {
    if (event.key === 'Escape' && props.closeOnEsc) {
        event.stopPropagation();
        close();
        return;
    }
    if (event.key !== 'Tab' || !panel.value) return;
    const nodes = Array.from(
        panel.value.querySelectorAll<HTMLElement>(
            'a[href], button:not([disabled]), input:not([disabled]), select:not([disabled]), textarea:not([disabled]), [tabindex]:not([tabindex="-1"])',
        ),
    ).filter((node) => node.offsetParent !== null);
    if (!nodes.length) return;
    const first = nodes[0];
    const last = nodes[nodes.length - 1];
    if (event.shiftKey && document.activeElement === first) {
        event.preventDefault();
        last.focus();
    } else if (!event.shiftKey && document.activeElement === last) {
        event.preventDefault();
        first.focus();
    }
}

function onBackdrop() {
    if (props.closeOnBackdrop) close();
}

watch(
    () => props.modelValue,
    async (open) => {
        if (typeof document === 'undefined') return;
        if (open) {
            previousFocus = document.activeElement instanceof HTMLElement ? document.activeElement : null;
            document.body.style.overflow = 'hidden';
            await nextTick();
            focusFirst();
            emit('opened');
        } else {
            document.body.style.overflow = '';
            previousFocus?.focus();
            previousFocus = null;
            emit('closed');
        }
    },
);

onBeforeUnmount(() => {
    if (typeof document !== 'undefined') document.body.style.overflow = '';
});
</script>

<template>
    <Teleport to="body">
        <Transition name="dialog">
            <div v-if="modelValue" class="dialog-backdrop" @click.self="onBackdrop">
                <div
                    ref="panel"
                    :class="['dialog-panel', size !== 'md' ? `is-${size}` : '']"
                    role="dialog"
                    aria-modal="true"
                    :aria-labelledby="titleId"
                    :aria-describedby="descId"
                    tabindex="-1"
                    @keydown="onKeydown"
                >
                    <div class="dialog-header">
                        <div class="min-w-0">
                            <h2 v-if="title" :id="titleId" class="dialog-title">{{ title }}</h2>
                            <p v-if="description" :id="descId" class="dialog-desc">{{ description }}</p>
                        </div>
                        <button type="button" class="cogs-iconbtn dialog-close" aria-label="关闭对话框" @click="close">
                            <Icon name="x" :size="16" />
                        </button>
                    </div>
                    <div class="dialog-body">
                        <slot />
                    </div>
                    <div v-if="$slots.footer" class="dialog-footer">
                        <slot name="footer" :close="close" />
                    </div>
                </div>
            </div>
        </Transition>
    </Teleport>
</template>
