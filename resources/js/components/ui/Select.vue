<script setup lang="ts">
import { computed, inject } from 'vue';
import { fieldContextKey } from './field';
import Icon from './Icon.vue';

defineOptions({ inheritAttrs: false });

type SelectOption = { label: string; value: string | number; disabled?: boolean };

const props = withDefaults(
    defineProps<{
        modelValue?: string | number | null;
        options?: SelectOption[];
        placeholder?: string;
        size?: 'sm' | 'md';
        disabled?: boolean;
        invalid?: boolean;
        required?: boolean;
        id?: string;
        name?: string;
    }>(),
    { options: () => [], size: 'md' },
);

const emit = defineEmits<{ 'update:modelValue': [value: string] }>();
const field = inject(fieldContextKey, null);

const controlId = computed(() => props.id ?? field?.controlId.value);
const invalid = computed(() => props.invalid ?? field?.invalid.value ?? false);
const describedBy = computed(() => field?.describedBy.value);
const required = computed(() => props.required ?? field?.required.value ?? false);

function onChange(event: Event) {
    emit('update:modelValue', (event.target as HTMLSelectElement).value);
}
</script>

<template>
    <div class="select-wrap">
        <select
            :id="controlId"
            v-bind="$attrs"
            :name="name"
            :class="['select', size === 'sm' ? 'input-sm' : '']"
            :value="modelValue ?? ''"
            :disabled="disabled"
            :required="required"
            :aria-invalid="invalid || undefined"
            :aria-describedby="describedBy"
            @change="onChange"
        >
            <option v-if="placeholder" value="">{{ placeholder }}</option>
            <option v-for="option in options" :key="option.value" :value="option.value" :disabled="option.disabled">
                {{ option.label }}
            </option>
            <slot />
        </select>
        <Icon name="chevron-down" :size="14" class="select-chevron" />
    </div>
</template>
