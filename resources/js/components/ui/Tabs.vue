<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, onMounted, ref, watch } from 'vue';

type TabItem = { id: string; label: string; disabled?: boolean; count?: number };

const props = withDefaults(
    defineProps<{
        modelValue: string;
        tabs: TabItem[];
        ariaLabel?: string;
    }>(),
    { ariaLabel: '标签页' },
);

const emit = defineEmits<{ 'update:modelValue': [value: string] }>();
defineOptions({ inheritAttrs: false });

const tabRefs = ref<HTMLButtonElement[]>([]);
const indicator = ref({ left: 0, width: 0 });
const indicatorStyle = computed(() => ({
    transform: `translateX(${indicator.value.left}px) scaleX(${indicator.value.width / 100})`,
}));

function measureIndicator() {
    const index = props.tabs.findIndex((tab) => tab.id === props.modelValue);
    const element = tabRefs.value[index];
    if (!element) {
        indicator.value = { left: 0, width: 0 };
        return;
    }
    indicator.value = { left: element.offsetLeft, width: element.offsetWidth };
}

function select(index: number) {
    const tab = props.tabs[index];
    if (!tab || tab.disabled) return;
    emit('update:modelValue', tab.id);
    nextTick(() => tabRefs.value[index]?.focus());
}

function onKeydown(event: KeyboardEvent, index: number) {
    const count = props.tabs.length;
    if (!count) return;
    if (event.key === 'Home' || event.key === 'End') {
        event.preventDefault();
        for (let i = 0; i < count; i += 1) {
            const target = event.key === 'Home' ? i : count - 1 - i;
            if (!props.tabs[target]?.disabled) {
                select(target);
                break;
            }
        }
        return;
    }
    const step =
        event.key === 'ArrowRight' || event.key === 'ArrowDown'
            ? 1
            : event.key === 'ArrowLeft' || event.key === 'ArrowUp'
              ? -1
              : 0;
    if (!step) return;
    event.preventDefault();
    for (let i = 1; i <= count; i += 1) {
        const target = (index + step * i + count * 10) % count;
        if (!props.tabs[target]?.disabled) {
            select(target);
            break;
        }
    }
}

watch(
    () => props.modelValue,
    () => nextTick(measureIndicator),
);
watch(
    () => props.tabs.length,
    () => nextTick(measureIndicator),
);

onMounted(() => {
    void nextTick(measureIndicator);
    window.addEventListener('resize', measureIndicator);
});

onBeforeUnmount(() => {
    window.removeEventListener('resize', measureIndicator);
});
</script>

<template>
    <div class="tabs" role="tablist" :aria-label="ariaLabel">
        <span class="tab-indicator" :style="indicatorStyle" aria-hidden="true" />
        <button
            v-for="(tab, index) in tabs"
            :id="`tab-${tab.id}`"
            :key="tab.id"
            ref="tabRefs"
            type="button"
            role="tab"
            class="tab"
            :class="{ 'is-active': modelValue === tab.id }"
            :aria-selected="modelValue === tab.id"
            :aria-controls="`panel-${tab.id}`"
            :tabindex="modelValue === tab.id ? 0 : -1"
            :disabled="tab.disabled"
            @click="select(index)"
            @keydown="onKeydown($event, index)"
        >
            <span>{{ tab.label }}</span>
            <span v-if="tab.count !== undefined" class="tab-count">{{ tab.count }}</span>
        </button>
    </div>
    <Transition name="tab-panel" mode="out-in">
        <div
            v-if="$slots[`panel-${modelValue}`]"
            :id="`panel-${modelValue}`"
            :key="modelValue"
            role="tabpanel"
            :aria-labelledby="`tab-${modelValue}`"
            class="tab-panel"
            tabindex="0"
        >
            <slot :name="`panel-${modelValue}`" />
        </div>
    </Transition>
</template>
