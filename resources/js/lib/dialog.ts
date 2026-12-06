import { router } from '@inertiajs/vue3';
import { computed, ref } from 'vue';

/** 「编辑」类对话框的通用状态：当前行 + 双向绑定的开关（关闭时清空当前行）。 */
export function useDialogModel<T>() {
    const current = ref<T | null>(null);
    const open = computed({
        get: () => current.value !== null,
        set: (value: boolean) => {
            if (!value) current.value = null;
        },
    });
    return { current, open };
}

/** 「确认删除」对话框的通用状态：待删行 + 删除中标记 + 提交删除请求。 */
export function useConfirmDelete<T>(endpoint: (row: T) => string) {
    const pending = ref<T | null>(null);
    const deleting = ref(false);
    const open = computed({
        get: () => pending.value !== null,
        set: (value: boolean) => {
            if (!value) pending.value = null;
        },
    });

    function confirm() {
        const row = pending.value;
        if (!row) return;
        deleting.value = true;
        router.post(
            endpoint(row),
            {},
            {
                preserveScroll: true,
                onFinish: () => {
                    deleting.value = false;
                },
                onSuccess: () => {
                    pending.value = null;
                },
            },
        );
    }

    return { pending, deleting, open, confirm };
}
