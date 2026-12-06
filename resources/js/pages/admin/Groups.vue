<script setup lang="ts">
import { Form } from '@inertiajs/vue3';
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
import { useDialogModel } from '../../lib/dialog';
import { filterRows } from '../../lib/text';

type GroupRow = { id: number; name: string; memo?: string | null; parent_id: number; admin_user_id: number };

const props = defineProps<{ groups: GroupRow[] }>();

const keyword = ref('');

const filtered = computed(() => filterRows(props.groups, keyword.value, (row) => [row.name, row.memo, row.id]));

const columns = [
    { key: 'id', label: 'GID', width: '80px' },
    { key: 'name', label: '名称' },
    { key: 'memo', label: '备注' },
    { key: 'parent', label: '上级', width: '160px' },
    { key: 'admin', label: '管理员', width: '140px' },
    { key: 'actions', label: '操作', align: 'right' as const, width: '96px' },
];

function groupName(id: number) {
    if (!id) return '顶级分组';
    return props.groups.find((group) => group.id === id)?.name ?? '分组 ' + id;
}

function userLabel(id: number) {
    return id ? 'UID ' + id : '—';
}

const { current: editing, open: editOpen } = useDialogModel<GroupRow>();
</script>

<template>
    <AppLayout>
        <PageHeader
            title="用户组"
            eyebrow="Admin · Groups"
            description="用户组用于分层管理可见范围与管理员；组可以挂在另一个组下面形成层级。"
        >
            <template #meta>
                <div class="mt-2 flex flex-wrap items-center gap-2">
                    <Badge variant="neutral">共 {{ groups.length }} 个分组</Badge>
                    <Badge v-if="keyword" variant="outline">匹配 {{ filtered.length }} 个</Badge>
                </div>
            </template>
        </PageHeader>

        <div class="space-y-6">
            <Field label="筛选分组" class="min-w-0 max-w-sm">
                <Input v-model="keyword" type="search" placeholder="按组名、备注或 GID 过滤" autocomplete="off" />
            </Field>

            <DataTable
                :columns="columns"
                :rows="filtered"
                row-key="id"
                :empty-title="keyword ? '没有匹配的分组' : '还没有用户组'"
                empty-description="用下方的「添加用户组」创建第一层分组；顶级分组的上级填 0。"
                caption="用户组列表"
            >
                <template #cell-id="{ row }">
                    <span class="tnum text-muted">{{ row.id }}</span>
                </template>
                <template #cell-name="{ row }">
                    <span class="text-sm font-medium">{{ row.name }}</span>
                </template>
                <template #cell-memo="{ row }">
                    <span class="text-sm text-muted">{{ row.memo || '—' }}</span>
                </template>
                <template #cell-parent="{ row }">
                    <span class="text-sm">{{ groupName(row.parent_id) }}</span>
                </template>
                <template #cell-admin="{ row }">
                    <span class="tnum text-sm text-muted">{{ userLabel(row.admin_user_id) }}</span>
                </template>
                <template #cell-actions="{ row }">
                    <Button variant="ghost" size="sm" @click="editing = row">编辑</Button>
                </template>
            </DataTable>

            <div class="grid gap-6 lg:grid-cols-2">
                <Form action="/admin/groups" method="post" class="space-y-4" v-slot="{ errors, processing }">
                    <Card title="添加用户组" description="上级 ID 填 0 表示顶级分组；管理员 UID 可留 0。">
                        <div class="space-y-4">
                            <Field
                                label="组名"
                                required
                                :error="errors.name"
                                hint="最多 64 个字符，全站唯一性由管理员自行维护。"
                            >
                                <Input name="name" required autocomplete="off" />
                            </Field>
                            <Field label="备注" :error="errors.memo">
                                <Input name="memo" autocomplete="off" />
                            </Field>
                            <div class="grid gap-4 sm:grid-cols-2">
                                <Field label="上级分组 GID" :error="errors.parent_id" hint="0 表示顶级。">
                                    <Input name="parent_id" type="number" :model-value="0" min="0" />
                                </Field>
                                <Field label="管理员 UID" :error="errors.admin_user_id" hint="0 表示暂不指定。">
                                    <Input name="admin_user_id" type="number" :model-value="0" min="0" />
                                </Field>
                            </div>
                        </div>
                        <template #footer>
                            <Button type="submit" variant="primary" :loading="processing">添加</Button>
                        </template>
                    </Card>
                </Form>

                <Form action="/admin/groups/assign" method="post" class="space-y-4" v-slot="{ errors, processing }">
                    <Card title="分配用户组" description="把某个用户移动到指定分组；用户在同一时间只属于一个组。">
                        <div class="space-y-4">
                            <Field label="用户 UID" required :error="errors.user_id" hint="在用户列表可查 UID。">
                                <Input name="user_id" type="number" required min="1" />
                            </Field>
                            <Field
                                label="目标分组 GID"
                                required
                                :error="errors.group_id"
                                hint="上表的 GID 列可直接参考。"
                            >
                                <Input name="group_id" type="number" required min="0" />
                            </Field>
                        </div>
                        <template #footer>
                            <Button type="submit" variant="secondary" :loading="processing">分配用户组</Button>
                        </template>
                    </Card>
                </Form>
            </div>
        </div>

        <Dialog
            v-model="editOpen"
            title="编辑用户组"
            :description="editing ? 'GID ' + editing.id + ' · ' + editing.name : ''"
            size="md"
        >
            <Form
                v-if="editing"
                :action="'/admin/groups/' + editing.id"
                method="post"
                class="space-y-4"
                v-slot="{ errors, processing }"
            >
                <Field label="组名" required :error="errors.name">
                    <Input name="name" :model-value="editing.name" required autocomplete="off" />
                </Field>
                <Field label="备注" :error="errors.memo">
                    <Input name="memo" :model-value="editing.memo ?? ''" autocomplete="off" />
                </Field>
                <div class="grid gap-4 sm:grid-cols-2">
                    <Field label="上级分组 GID" :error="errors.parent_id" hint="0 表示顶级。">
                        <Input name="parent_id" type="number" :model-value="editing.parent_id" min="0" />
                    </Field>
                    <Field label="管理员 UID" :error="errors.admin_user_id" hint="0 表示不指定。">
                        <Input name="admin_user_id" type="number" :model-value="editing.admin_user_id" min="0" />
                    </Field>
                </div>
                <div class="flex justify-end gap-2 pt-2">
                    <Button variant="secondary" type="button" @click="editOpen = false">取消</Button>
                    <Button variant="primary" type="submit" :loading="processing">保存</Button>
                </div>
            </Form>
        </Dialog>
    </AppLayout>
</template>
