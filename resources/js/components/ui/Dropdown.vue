<script setup lang="ts">
import { nextTick, onBeforeUnmount, onMounted, ref, useId, watch } from 'vue';

const props = withDefaults(
    defineProps<{
        align?: 'start' | 'end';
        width?: string;
        disabled?: boolean;
        label?: string;
    }>(),
    { align: 'start', width: '', disabled: false, label: '' },
);

const open = ref(false);
const root = ref<HTMLElement | null>(null);
const menu = ref<HTMLElement | null>(null);
const uid = useId();
const triggerId = `dropdown-trigger-${uid}`;
const menuId = `dropdown-menu-${uid}`;

function toggle() {
    if (props.disabled) return;
    open.value = !open.value;
}

function close(focusTrigger = false) {
    open.value = false;
    if (focusTrigger) document.getElementById(triggerId)?.focus();
}

function items(): HTMLElement[] {
    return Array.from(menu.value?.querySelectorAll<HTMLElement>('[role="menuitem"]:not([disabled])') ?? []);
}

function move(step: number) {
    const nodes = items();
    if (!nodes.length) return;
    const index = nodes.indexOf(document.activeElement as HTMLElement);
    const next = index < 0 ? (step > 0 ? 0 : nodes.length - 1) : (index + step + nodes.length) % nodes.length;
    nextTick(() => nodes[next]?.focus());
}

function onMenuKeydown(event: KeyboardEvent) {
    if (event.key === 'Escape') {
        event.stopPropagation();
        close(true);
    } else if (event.key === 'ArrowDown') {
        event.preventDefault();
        move(1);
    } else if (event.key === 'ArrowUp') {
        event.preventDefault();
        move(-1);
    } else if (event.key === 'Tab') {
        close();
    }
}

function onDocumentPointer(event: PointerEvent) {
    if (!root.value?.contains(event.target as Node)) close();
}

function onDocumentKey(event: KeyboardEvent) {
    if (open.value && event.key === 'Escape') close(true);
}

watch(open, async (value) => {
    if (!value) return;
    await nextTick();
    items()[0]?.focus();
});

onMounted(() => {
    document.addEventListener('pointerdown', onDocumentPointer);
    document.addEventListener('keydown', onDocumentKey);
});

onBeforeUnmount(() => {
    document.removeEventListener('pointerdown', onDocumentPointer);
    document.removeEventListener('keydown', onDocumentKey);
});
</script>

<template>
    <div ref="root" class="dropdown">
        <slot name="trigger" :open="open" :toggle="toggle" :trigger-id="triggerId" :menu-id="menuId" :expanded="open" />
        <Transition name="dropdown">
            <div
                v-if="open"
                :id="menuId"
                ref="menu"
                class="dropdown-menu"
                :class="[{ 'is-end': align === 'end' }, width]"
                role="menu"
                :aria-labelledby="triggerId"
                :aria-label="label || undefined"
                @keydown="onMenuKeydown"
            >
                <slot :close="close" />
            </div>
        </Transition>
    </div>
</template>
