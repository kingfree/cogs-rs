<script setup lang="ts">
import { Form, Link, useForm } from '@inertiajs/vue3';
import { computed, ref } from 'vue';
import AppLayout from '../../layouts/AppLayout.vue';
import Button from '../../components/ui/Button.vue';
import Card from '../../components/ui/Card.vue';
import DataTable from '../../components/ui/DataTable.vue';
import Dialog from '../../components/ui/Dialog.vue';
import Field from '../../components/ui/Field.vue';
import PageHeader from '../../components/ui/PageHeader.vue';

type FileRow = { name: string };
type Column = { key: string; label: string; align?: 'left' | 'center' | 'right'; width?: string; sortable?: boolean };

const props = defineProps<{
    problem: { id: number; name: string; filename: string };
    files: string[];
}>();

const rows = computed<FileRow[]>(() => props.files.map((name) => ({ name })));
const columns: Column[] = [
    { key: 'name', label: '文件名' },
    { key: 'actions', label: '操作', align: 'right', width: '150px' },
];

const open = ref(false);
const target = ref('');
const deleting = useForm({ name: '' });

function askDelete(name: string) {
    target.value = name;
    open.value = true;
}

function confirmDelete() {
    deleting.name = target.value;
    deleting.post(`/problems/${props.problem.id}/testdata/delete`, {
        preserveScroll: true,
        onSuccess: () => {
            open.value = false;
            target.value = '';
        },
    });
}

function downloadUrl(name: string) {
    return `/problems/${props.problem.id}/testdata/download?name=${encodeURIComponent(name)}`;
}
</script>

<template>
    <AppLayout>
        <PageHeader
            title="测试数据"
            :description="`${problem.name} · storage/app/problems/${problem.filename}/`"
            :eyebrow="`P${problem.id}`"
        >
            <template #actions>
                <Link href="#upload" class="btn btn-secondary">上传测试数据</Link>
                <Link :href="`/problems/${problem.id}`" class="btn btn-secondary">返回题目</Link>
            </template>
        </PageHeader>

        <section class="space-y-3">
            <div class="flex flex-wrap items-center justify-between gap-2">
                <div>
                    <h2 class="text-[17px] font-semibold leading-snug">文件列表</h2>
                    <p class="text-xs text-muted">共 {{ files.length }} 个测试数据文件</p>
                </div>
            </div>
            <DataTable
                :columns="columns"
                :rows="rows"
                :row-key="(row: FileRow) => row.name"
                dense
                caption="测试数据文件列表"
                empty-title="还没有测试数据"
                empty-description="上传 .in 与 .out 文件后即可评测该题。"
            >
                <template #cell-name="{ row }">
                    <code class="text-xs">{{ row.name }}</code>
                </template>
                <template #cell-actions="{ row }">
                    <div class="flex items-center justify-end gap-2">
                        <Link :href="downloadUrl(row.name)" class="text-xs text-accent hover:underline">下载</Link>
                        <Button
                            variant="danger"
                            size="sm"
                            :aria-label="`删除 ${row.name}`"
                            @click="askDelete(row.name)"
                        >
                            删除
                        </Button>
                    </div>
                </template>
            </DataTable>
        </section>

        <Card id="upload" title="上传测试数据" description="支持 .in / .out / .ans，同名文件会被覆盖。" class="mt-6">
            <Form
                :action="`/problems/${problem.id}/testdata`"
                method="post"
                enctype="multipart/form-data"
                class="max-w-xl space-y-3"
                v-slot="{ errors, processing }"
            >
                <Field
                    label="数据文件"
                    id="testdata-file"
                    :error="errors.file"
                    hint="单个文件上传，文件名决定测试点编号。"
                >
                    <input
                        id="testdata-file"
                        type="file"
                        name="file"
                        accept=".in,.out,.ans"
                        class="input"
                        required
                        aria-describedby="testdata-file-hint"
                    />
                </Field>
                <Button type="submit" variant="primary" :loading="processing">上传</Button>
            </Form>
        </Card>

        <Dialog v-model="open" title="删除测试数据" :description="`确定删除 ${target} 吗？`" size="sm">
            <p class="text-sm text-muted">删除后需要重新上传同名文件，否则评测会缺少对应测试点。</p>
            <p v-if="deleting.hasErrors" class="mt-2 text-sm text-danger" role="alert">删除失败，请确认权限后重试。</p>
            <template #footer="{ close }">
                <Button variant="secondary" @click="close">取消</Button>
                <Button variant="danger" :loading="deleting.processing" @click="confirmDelete">删除文件</Button>
            </template>
        </Dialog>
    </AppLayout>
</template>
