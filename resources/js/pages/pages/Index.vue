<script setup lang="ts">
import { Link, router } from '@inertiajs/vue3';
import { computed, ref } from 'vue';
import AppLayout from '../../layouts/AppLayout.vue';
import Button from '../../components/ui/Button.vue';
import DataTable from '../../components/ui/DataTable.vue';
import Field from '../../components/ui/Field.vue';
import Icon from '../../components/ui/Icon.vue';
import Input from '../../components/ui/Input.vue';
import PageHeader from '../../components/ui/PageHeader.vue';
import Pagination from '../../components/ui/Pagination.vue';
import { formatTime } from '../../lib/text';

type PageRow = { id: number; title: string; posted_at: number; edited_at: number };
type Column = { key: string; label: string; align?: 'left' | 'center' | 'right'; width?: string; sortable?: boolean };

const props = defineProps<{
    pages: {
        data: PageRow[];
        links: { url: string | null; label: string; active: boolean }[];
        total?: number;
        from?: number | null;
        to?: number | null;
    };
    filters: { key?: string | null };
    canEdit: boolean;
}>();

const keyword = ref(props.filters.key ?? '');

const columns = computed<Column[]>(() => {
    const base: Column[] = [
        { key: 'id', label: 'ID', width: '80px' },
        { key: 'title', label: '标题' },
        { key: 'posted_at', label: '发布', width: '150px' },
        { key: 'edited_at', label: '更新', width: '150px' },
    ];
    if (props.canEdit) base.push({ key: 'actions', label: '操作', align: 'right', width: '90px' });
    return base;
});

const when = (ts: number) =>
    ts
        ? formatTime(ts, { year: 'numeric', month: '2-digit', day: '2-digit', hour: '2-digit', minute: '2-digit' })
        : '—';

function search() {
    const params: Record<string, string> = {};
    if (keyword.value.trim()) params.key = keyword.value.trim();
    router.get('/pages', params, { preserveScroll: true, preserveState: true });
}
</script>

<template>
    <AppLayout>
        <PageHeader title="页面" description="站点公告、说明与文档。" eyebrow="内容">
            <template #meta>
                <p v-if="pages.total !== undefined" class="tnum mt-1 text-xs text-muted">
                    共 {{ pages.total }} 个页面
                    <template v-if="pages.from && pages.to">· 当前 {{ pages.from }}–{{ pages.to }}</template>
                </p>
            </template>
            <template #actions>
                <Link v-if="canEdit" href="/pages/create" class="btn btn-primary">
                    <Icon name="plus" :size="15" />
                    新建页面
                </Link>
            </template>
        </PageHeader>

        <form
            class="mb-4 flex flex-wrap items-end gap-2 sm:gap-3"
            role="search"
            aria-label="筛选页面"
            @submit.prevent="search()"
        >
            <Field label="关键词" class="min-w-0 w-full sm:w-72">
                <Input v-model="keyword" name="key" type="search" placeholder="搜索标题或正文" />
            </Field>
            <Button type="submit" variant="secondary" icon="filter" class="self-end">检索</Button>
        </form>

        <DataTable
            :columns="columns"
            :rows="pages.data"
            :row-key="(row: PageRow) => row.id"
            caption="页面列表"
            empty-title="没有匹配的页面"
            empty-description="换个关键词再试，或新建一个页面。"
        >
            <template #cell-id="{ row }">
                <span class="tnum text-faint">{{ row.id }}</span>
            </template>
            <template #cell-title="{ row }">
                <Link :href="`/pages/${row.id}`">{{ row.title }}</Link>
            </template>
            <template #cell-posted_at="{ row }">
                <span class="tnum text-muted">{{ when(row.posted_at) }}</span>
            </template>
            <template #cell-edited_at="{ row }">
                <span class="tnum text-muted">{{ when(row.edited_at) }}</span>
            </template>
            <template #cell-actions="{ row }">
                <Link :href="`/pages/${row.id}/edit`" class="text-xs">编辑</Link>
            </template>
        </DataTable>

        <Pagination v-if="pages.links.length > 3" class="mt-4" :links="pages.links" aria-label="页面分页" />
    </AppLayout>
</template>
