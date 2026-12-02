import type { ComputedRef, InjectionKey } from 'vue';

export type FieldContext = {
    controlId: ComputedRef<string>;
    describedBy: ComputedRef<string | undefined>;
    invalid: ComputedRef<boolean>;
    required: ComputedRef<boolean>;
};

export const fieldContextKey: InjectionKey<FieldContext> = Symbol('cogs-field');
