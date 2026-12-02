<script setup lang="ts">
import { computed, provide, useId } from 'vue';
import { fieldContextKey } from './field';

const props = withDefaults(
    defineProps<{
        label: string;
        hint?: string;
        error?: string;
        required?: boolean;
        id?: string;
    }>(),
    { required: false },
);

const uid = useId();
const controlId = computed(() => props.id ?? `field-${uid}`);
const hintId = computed(() => (props.hint ? `${controlId.value}-hint` : undefined));
const errorId = computed(() => (props.error ? `${controlId.value}-error` : undefined));
const describedBy = computed(() => [hintId.value, errorId.value].filter(Boolean).join(' ') || undefined);
const invalid = computed(() => Boolean(props.error));

provide(fieldContextKey, {
    controlId,
    describedBy,
    invalid,
    required: computed(() => Boolean(props.required)),
});
</script>

<template>
    <div class="field" :class="{ 'is-invalid': invalid }">
        <label :for="controlId" class="field-label">
            {{ label }}<span v-if="required" class="field-required" aria-hidden="true">*</span>
        </label>
        <slot :id="controlId" :described-by="describedBy" :invalid="invalid" />
        <p v-if="hint" :id="hintId" class="field-hint">{{ hint }}</p>
        <p v-if="error" :id="errorId" class="field-error" role="alert">{{ error }}</p>
    </div>
</template>
