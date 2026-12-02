<script setup lang="ts">
import { computed, inject, ref } from 'vue';
import { fieldContextKey } from './field';
import Icon from './Icon.vue';

defineOptions({ inheritAttrs: false });

const props = withDefaults(
    defineProps<{
        modelValue?: string | number | null;
        type?: string;
        size?: 'sm' | 'md';
        disabled?: boolean;
        invalid?: boolean;
        required?: boolean;
        id?: string;
        name?: string;
        placeholder?: string;
        autocomplete?: string;
    }>(),
    { type: 'text', size: 'md' },
);

const emit = defineEmits<{ 'update:modelValue': [value: string] }>();
const field = inject(fieldContextKey, null);
const reveal = ref(false);

const controlId = computed(() => props.id ?? field?.controlId.value);
const invalid = computed(() => props.invalid ?? field?.invalid.value ?? false);
const describedBy = computed(() => field?.describedBy.value);
const required = computed(() => props.required ?? field?.required.value ?? false);
const inputType = computed(() => (props.type === 'password' && reveal.value ? 'text' : props.type));
const isPassword = computed(() => props.type === 'password');

function onInput(event: Event) {
    emit('update:modelValue', (event.target as HTMLInputElement).value);
}
</script>

<template>
    <div :class="isPassword ? 'input-wrap' : ''">
        <input
            :id="controlId"
            v-bind="$attrs"
            :type="inputType"
            :name="name"
            :class="['input', size === 'sm' ? 'input-sm' : '']"
            :value="modelValue ?? ''"
            :placeholder="placeholder"
            :autocomplete="autocomplete"
            :disabled="disabled"
            :required="required"
            :aria-invalid="invalid || undefined"
            :aria-describedby="describedBy"
            @input="onInput"
        />
        <button
            v-if="isPassword"
            type="button"
            class="input-action"
            :aria-label="reveal ? '隐藏密码' : '显示密码'"
            :aria-pressed="reveal"
            @click="reveal = !reveal"
        >
            <Icon :name="reveal ? 'eye-off' : 'eye'" :size="15" />
        </button>
    </div>
</template>
