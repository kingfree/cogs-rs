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

type CategoryRow = { id: number; name: string; memo?: string | null };

const props = defineProps<{ categories: CategoryRow[] }>();

const keyword = ref('');

const filtered = computed(() => {
    const query = keyword.value.trim().toLowerCase();
    if (!query) return props.categories;
    return props.categories.filter(
        (category) =>
            category.name.toLowerCase().includes(query) ||
            (category.memo ?? '').toLowerCase().includes(query) ||
            String(category.id).includes(query),
    );
});

const columns = [
    { key: 'id', label: 'ID', width: '80px' },
    { key: 'name', label: '名称' },
    { key: 'memo', label: '备注' },
    { key: 'actions', label: '操作', align: 'right' as const, width: '160px' },
];

const editing = ref<CategoryRow | null>(null);
const editOpen = computed({
    get: () => editing.value !== null,
    set: (open: boolean) => {
        if (!open) editing.value = null;
    },
});

function openEdit(category: CategoryRow) {
    editing.value = category;
}

const pending = ref<CategoryRow | null>(null);
const deleting = ref(false);

const confirmOpen = computed({
    get: () => pending.value !== null,
    set: (open: boolean) => {
        if (!open) pending.value = null;
    },
});

const confirmDescription = computed(() =>
    pending.value
        ? '确定删除分类「' + pending.value.name + '」吗？已打上该分类的题目不会再显示这个标签。'
        : '',
);

function askDelete(category: CategoryRow) {
    pending.value = category;
}

function confirmDelete() {
    const category = pending.value;
    if (!category) return;
    deleting.value = true;
    router.post(
        '/admin/categories/' + category.id + '/delete',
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
            title="题目标签分类"
            eyebrow="Admin · Categories"
            description="分类用于题目筛选与侧栏标签；名称会直接出现在题目列表与筛选器里。"
        >
            <template #meta>
                <div class="mt-2 flex flex-wrap items-center gap-2">
                    <Badge variant="neutral">共 {{ categories.length }} 个分类</Badge>
                    <Badge v-if="keyword" variant="outline">匹配 {{ filtered.length }} 个</Badge>
                </div>
            </template>
        </PageHeader>

        <div class="space-y-6">
            <Field label="筛选分类" class="min-w-0 max-w-sm">
                <Input v-model="keyword" type="search" placeholder="按分类名、备注或 ID 过滤" autocomplete="off" />
            </Field>

            <DataTable
                :columns="columns"
                :rows="filtered"
                row-key="id"
                :empty-title="keyword ? '没有匹配的分类' : '还没有分类'"
                empty-description="用下方表单添加第一个分类，然后在题目编辑页给题目打标签。"
                caption="题目标签分类列表"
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
                <template #cell-actions="{ row }">
                    <div class="flex flex-wrap justify-end gap-1">
                        <Button variant="ghost" size="sm" @click="openEdit(row)">编辑</Button>
                        <Button variant="ghost" size="sm" @click="askDelete(row)">删除</Button>
                    </div>
                </template>
            </DataTable>

            <Form action="/admin/categories" method="post" class="max-w-2xl space-y-4" v-slot="{ errors, processing }">
                <Card title="添加分类" description="名称建议短语化（如「动态规划」「图论」），方便在筛选器里并排显示。">
                    <div class="space-y-4">
                        <Field label="分类名" required :error="errors.name" hint="最多 64 个字符。">
                            <Input name="name" required autocomplete="off" />
                        </Field>
                        <Field label="备注" :error="errors.memo" hint="可选，仅后台可见。">
                            <Input name="memo" autocomplete="off" />
                        </Field>
                    </div>
                    <template #footer>
                        <Button type="submit" variant="primary" :loading="processing">添加</Button>
                    </template>
                </Card>
            </Form>
        </div>

        <Dialog v-model="editOpen" title="编辑分类" :description="editing ? 'ID ' + editing.id : ''" size="sm">
            <Form
                v-if="editing"
                :action="'/admin/categories/' + editing.id"
                method="post"
                class="space-y-4"
                v-slot="{ errors, processing }"
            >
                <Field label="分类名" required :error="errors.name">
                    <Input name="name" :model-value="editing.name" required autocomplete="off" />
                </Field>
                <Field label="备注" :error="errors.memo">
                    <Input name="memo" :model-value="editing.memo ?? ''" autocomplete="off" />
                </Field>
                <div class="flex justify-end gap-2 pt-2">
                    <Button variant="secondary" type="button" @click="editOpen = false">取消</Button>
                    <Button variant="primary" type="submit" :loading="processing">保存</Button>
                </div>
            </Form>
        </Dialog>

        <Dialog v-model="confirmOpen" title="删除分类" :description="confirmDescription" size="sm">
            <p class="text-sm text-muted">删除后题目上已存在的分类关联会失效；操作不可撤销。</p>
            <template #footer="{ close }">
                <Button variant="secondary" @click="close">取消</Button>
                <Button variant="danger" :loading="deleting" @click="confirmDelete">删除</Button>
            </template>
        </Dialog>
    </AppLayout>
</template>
