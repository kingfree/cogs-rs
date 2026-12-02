<script setup lang="ts">
import { Form, router } from '@inertiajs/vue3';
import { computed, ref } from 'vue';
import AppLayout from '../../layouts/AppLayout.vue';
import Badge from '../../components/ui/Badge.vue';
import Button from '../../components/ui/Button.vue';
import Card from '../../components/ui/Card.vue';
import DataTable from '../../components/ui/DataTable.vue';
import Dialog from '../../components/ui/Dialog.vue';
import Field from '../../components/ui/Field.vue';
import Input from '../../components/ui/Input.vue';
import PageHeader from '../../components/ui/PageHeader.vue';
import Pagination from '../../components/ui/Pagination.vue';
import Select from '../../components/ui/Select.vue';

type PrivilegeUser = { id: number; name: string; username: string };
type PrivilegeRow = { id: number; privilege: number; enabled: boolean; user?: PrivilegeUser | null };
type CatalogItem = { id: number; name: string };

const props = defineProps<{
    privileges: {
        data: PrivilegeRow[];
        links: { url: string | null; label: string; active: boolean }[];
        total?: number;
        current_page?: number;
        last_page?: number;
    };
    catalog: CatalogItem[];
}>();

const total = computed(() => props.privileges.total ?? props.privileges.data.length);
const paginationLinks = computed(() => props.privileges.links);

const catalogOptions = computed(() => props.catalog.map((item) => ({ label: item.name, value: String(item.id) })));

function privilegeName(code: number) {
    return props.catalog.find((item) => item.id === code)?.name ?? '权限 ' + code;
}

function displayName(user?: PrivilegeUser | null) {
    if (!user) return '未知用户';
    return user.name || user.username;
}

const columns = [
    { key: 'user', label: '用户' },
    { key: 'privilege', label: '权限' },
    { key: 'enabled', label: '状态', width: '96px' },
    { key: 'actions', label: '操作', align: 'right' as const, width: '96px' },
];

const pending = ref<PrivilegeRow | null>(null);
const deleting = ref(false);

const confirmOpen = computed({
    get: () => pending.value !== null,
    set: (open: boolean) => {
        if (!open) pending.value = null;
    },
});

const confirmDescription = computed(() => {
    const row = pending.value;
    if (!row) return '';
    return '确定删除 ' + displayName(row.user) + ' 的「' + privilegeName(row.privilege) + '」吗？删除后该用户立即失去这项能力。';
});

function askDelete(row: PrivilegeRow) {
    pending.value = row;
}

function confirmDelete() {
    const row = pending.value;
    if (!row) return;
    deleting.value = true;
    router.post(
        '/admin/privileges/' + row.id + '/delete',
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
</script>

<template>
    <AppLayout>
        <PageHeader
            title="权限管理"
            eyebrow="Admin · Privileges"
            description="按权限位授予用户能力。权限名来自后端权限目录；删除会立即收回该权限。"
        >
            <template #meta>
                <div class="mt-2 flex flex-wrap items-center gap-2">
                    <Badge variant="neutral">共 {{ total }} 条授权</Badge>
                    <Badge v-if="privileges.current_page && privileges.last_page" variant="outline">
                        第 {{ privileges.current_page }} / {{ privileges.last_page }} 页
                    </Badge>
                </div>
            </template>
        </PageHeader>

        <div class="space-y-6">
            <Form action="/admin/privileges" method="post" class="max-w-2xl space-y-4" v-slot="{ errors, processing }">
                <Card title="授予权限" description="同一个用户对同一权限位只会保留一条记录。">
                    <div class="space-y-4">
                        <Field label="用户 UID" required :error="errors.user_id" hint="在用户列表里可查 UID。">
                            <Input name="user_id" type="number" required min="1" placeholder="例如 12" />
                        </Field>
                        <Field label="权限" required :error="errors.privilege" hint="权限位含义与后台目录一致。">
                            <Select name="privilege" :options="catalogOptions" placeholder="选择权限" required />
                        </Field>
                    </div>
                    <template #footer>
                        <Button type="submit" variant="primary" :loading="processing">添加权限</Button>
                    </template>
                </Card>
            </Form>

            <div>
                <DataTable
                    :columns="columns"
                    :rows="privileges.data"
                    row-key="id"
                    empty-title="还没有任何授权"
                    empty-description="用上方表单给用户授予第一项权限；管理员与超级权限由账号本身决定。"
                    caption="权限列表"
                >
                    <template #cell-user="{ row }">
                        <span class="text-sm">{{ displayName(row.user) }}</span>
                        <span v-if="row.user" class="text-xs text-faint">@{{ row.user.username }}</span>
                    </template>
                    <template #cell-privilege="{ row }">
                        <span class="text-sm">{{ privilegeName(row.privilege) }}</span>
                        <span class="ml-1 tnum text-xs text-faint">#{{ row.privilege }}</span>
                    </template>
                    <template #cell-enabled="{ row }">
                        <Badge :variant="row.enabled ? 'success' : 'neutral'" :dot="row.enabled">
                            {{ row.enabled ? '启用' : '停用' }}
                        </Badge>
                    </template>
                    <template #cell-actions="{ row }">
                        <Button
                            variant="ghost"
                            size="sm"
                            icon="x-circle"
                            :aria-label="'删除 ' + displayName(row.user) + ' 的 ' + privilegeName(row.privilege)"
                            @click="askDelete(row)"
                        >
                            删除
                        </Button>
                    </template>
                </DataTable>
                <Pagination v-if="paginationLinks.length" class="mt-4" :links="paginationLinks" aria-label="权限分页" />
            </div>
        </div>

        <Dialog v-model="confirmOpen" title="删除权限" :description="confirmDescription" size="sm">
            <p class="text-sm text-muted">删除后该用户立即失去这项能力，操作不可撤销。</p>
            <template #footer="{ close }">
                <Button variant="secondary" @click="close">取消</Button>
                <Button variant="danger" :loading="deleting" @click="confirmDelete">删除</Button>
            </template>
        </Dialog>
    </AppLayout>
</template>
