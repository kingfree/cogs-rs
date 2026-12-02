<script setup lang="ts">
import { computed, inject } from 'vue';
import { fieldContextKey } from './field';

defineOptions({ inheritAttrs: false });

const props = withDefaults(
    defineProps<{
        modelValue?: string | null;
        rows?: number;
        disabled?: boolean;
        invalid?: boolean;
        required?: boolean;
        id?: string;
        name?: string;
        placeholder?: string;
    }>(),
    { rows: 4 },
);

const emit = defineEmits<{ 'update:modelValue': [value: string] }>();
const field = inject(fieldContextKey, null);

const controlId = computed(() => props.id ?? field?.controlId.value);
const invalid = computed(() => props.invalid ?? field?.invalid.value ?? false);
const describedBy = computed(() => field?.describedBy.value);
const required = computed(() => props.required ?? field?.required.value ?? false);

function onInput(event: Event) {
    emit('update:modelValue', (event.target as HTMLTextAreaElement).value);
}
</script>

<template>
    <textarea
        :id="controlId"
        v-bind="$attrs"
        :name="name"
        class="textarea"
        :rows="rows"
        :value="modelValue ?? ''"
        :placeholder="placeholder"
        :disabled="disabled"
        :required="required"
        :aria-invalid="invalid || undefined"
        :aria-describedby="describedBy"
        @input="onInput"
    />
</template>
