<script setup lang="ts">
import { router, usePage } from '@inertiajs/vue3';
import { computed, ref } from 'vue';
import AppLayout from '../../layouts/AppLayout.vue';
import Alert from '../../components/ui/Alert.vue';
import Badge from '../../components/ui/Badge.vue';
import Button from '../../components/ui/Button.vue';
import DataTable from '../../components/ui/DataTable.vue';
import Field from '../../components/ui/Field.vue';
import Input from '../../components/ui/Input.vue';
import PageHeader from '../../components/ui/PageHeader.vue';
import Pagination from '../../components/ui/Pagination.vue';

type LogUser = { username: string; name: string };
type LogRow = { id: number; ip?: string | null; user_agent?: string | null; logged_at: number; user?: LogUser | null };

const props = defineProps<{
    logs: {
        data: LogRow[];
        links: { url: string | null; label: string; active: boolean }[];
        total?: number;
        current_page?: number;
        last_page?: number;
    };
    uid: number;
    canViewAll: boolean;
}>();

const page = usePage();
const viewerId = computed(() => {
    const auth = page.props.auth as { id: number } | null | undefined;
    return auth ? Number(auth.id) : 0;
});

const total = computed(() => props.logs.total ?? props.logs.data.length);
const paginationLinks = computed(() => props.logs.links);
const uidInput = ref(String(props.uid));

const columns = [
    { key: 'user', label: '用户', width: '200px' },
    { key: 'ip', label: 'IP', width: '150px' },
    { key: 'user_agent', label: '客户端' },
    { key: 'logged_at', label: '登录时间', align: 'right' as const, width: '180px' },
];

function when(ts: number) {
    return new Date(ts * 1000).toLocaleString();
}

function applyUid() {
    const value = uidInput.value.trim();
    router.get('/admin/login-logs', value ? { uid: value } : {}, { preserveState: true, preserveScroll: true });
}

function resetToMine() {
    uidInput.value = viewerId.value ? String(viewerId.value) : '';
    router.get('/admin/login-logs', {}, { preserveState: true, preserveScroll: true });
}
</script>

<template>
    <AppLayout>
        <PageHeader
            title="登录记录"
            eyebrow="Admin · Login logs"
            :description="
                canViewAll ? '按 UID 查看任意用户的登录记录，默认显示自己的记录。' : '当前账号只能查看自己的登录记录。'
            "
        >
            <template #meta>
                <div class="mt-2 flex flex-wrap items-center gap-2">
                    <Badge variant="accent">UID {{ uid }}</Badge>
                    <Badge variant="neutral">共 {{ total }} 条</Badge>
                    <Badge v-if="logs.current_page && logs.last_page" variant="outline">
                        第 {{ logs.current_page }} / {{ logs.last_page }} 页
                    </Badge>
                </div>
            </template>
            <template #actions>
                <Button v-if="canViewAll && uid !== viewerId" variant="secondary" icon="refresh" @click="resetToMine">
                    查看我的记录
                </Button>
            </template>
        </PageHeader>

        <div class="space-y-4">
            <Alert v-if="!canViewAll" variant="info" title="仅显示本人记录">
                查看其他用户的登录记录需要「用户查看」权限；如需排查他人账号问题，请联系管理员。
            </Alert>

            <form class="flex flex-wrap items-end gap-2 sm:gap-3" role="search" @submit.prevent="applyUid">
                <Field label="用户 UID" class="min-w-0 w-full sm:w-56">
                    <Input
                        v-model="uidInput"
                        name="uid"
                        type="number"
                        min="1"
                        :disabled="!canViewAll"
                        placeholder="例如 12（留空查看自己）"
                    />
                </Field>
                <Button type="submit" variant="secondary" icon="search" class="self-end" :disabled="!canViewAll"
                    >检索</Button
                >
            </form>

            <div>
                <DataTable
                    :columns="columns"
                    :rows="logs.data"
                    row-key="id"
                    empty-title="没有登录记录"
                    empty-description="该用户还没有登录过，或记录已被清理。"
                    caption="登录记录列表"
                >
                    <template #cell-user="{ row }">
                        <span class="text-sm">{{ row.user?.name || row.user?.username || '已删除用户' }}</span>
                        <p v-if="row.user" class="text-xs text-faint">@{{ row.user.username }}</p>
                    </template>
                    <template #cell-ip="{ row }">
                        <code class="text-xs">{{ row.ip || '—' }}</code>
                    </template>
                    <template #cell-user_agent="{ row }">
                        <span class="block max-w-[36ch] truncate text-xs text-muted" :title="row.user_agent ?? ''">
                            {{ row.user_agent || '—' }}
                        </span>
                    </template>
                    <template #cell-logged_at="{ row }">
                        <span class="tnum text-xs">{{ when(row.logged_at) }}</span>
                    </template>
                </DataTable>
                <Pagination
                    v-if="paginationLinks.length"
                    class="mt-4"
                    :links="paginationLinks"
                    aria-label="登录记录分页"
                />
            </div>
        </div>
    </AppLayout>
</template>
