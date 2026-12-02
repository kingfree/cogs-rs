<script setup lang="ts">
import { Link, router } from '@inertiajs/vue3';
import { computed, ref } from 'vue';
import AppLayout from '../../layouts/AppLayout.vue';
import Badge from '../../components/ui/Badge.vue';
import Button from '../../components/ui/Button.vue';
import DataTable from '../../components/ui/DataTable.vue';
import Field from '../../components/ui/Field.vue';
import Icon from '../../components/ui/Icon.vue';
import Input from '../../components/ui/Input.vue';
import PageHeader from '../../components/ui/PageHeader.vue';
import Pagination from '../../components/ui/Pagination.vue';
import Select from '../../components/ui/Select.vue';

type ProblemRow = {
    id: number;
    name: string;
    filename: string;
    accept_count: number;
    submit_count: number;
    difficulty: number;
    time_limit: number;
    memory_limit?: number | null;
    plugin: number;
    submittable: boolean;
};

type Column = {
    key: string;
    label: string;
    align?: 'left' | 'center' | 'right';
    width?: string;
    sortable?: boolean;
};

const props = defineProps<{
    problems: {
        data: ProblemRow[];
        links: { url: string | null; label: string; active: boolean }[];
        total?: number;
        from?: number | null;
        to?: number | null;
    };
    categories: { id: number; name: string }[];
    filters: {
        key?: string | null;
        caid?: number | null;
        diff?: number | null;
        rank?: string | null;
        order?: string | null;
    };
    canCreate: boolean;
    canEdit: boolean;
}>();

const difficulty = ref(props.filters.diff == null ? '' : String(props.filters.diff));
const category = ref(props.filters.caid == null ? '' : String(props.filters.caid));
const keyword = ref(props.filters.key ?? '');

const categoryOptions = computed(() =>
    props.categories.map((item) => ({ label: item.name, value: String(item.id) })),
);

const difficultyOptions = Array.from({ length: 10 }, (_, index) => ({
    label: `难度 ${index + 1}`,
    value: String(index + 1),
}));

const columns: Column[] = [
    { key: 'id', label: 'PID', width: '82px', sortable: true },
    { key: 'name', label: '标题', sortable: true },
    { key: 'filename', label: '文件名', sortable: true },
    { key: 'time_limit', label: '时限', align: 'right', sortable: true },
    { key: 'memory_limit', label: '内存', align: 'right' },
    { key: 'difficulty', label: '难度', align: 'right', sortable: true },
    { key: 'plugin', label: '插件', sortable: true },
    { key: 'accept_count', label: '通过', align: 'right', sortable: true },
    { key: 'submit_count', label: '提交', align: 'right', sortable: true },
    { key: 'rate', label: '通过率', align: 'right' },
];

const rankToKey: Record<string, string> = {
    pid: 'id',
    name: 'name',
    filename: 'filename',
    timelimit: 'time_limit',
    difficulty: 'difficulty',
    plugin: 'plugin',
    acceptcnt: 'accept_count',
    submitcnt: 'submit_count',
};
const keyToRank: Record<string, string> = {
    id: 'pid',
    name: 'name',
    filename: 'filename',
    time_limit: 'timelimit',
    difficulty: 'difficulty',
    plugin: 'plugin',
    accept_count: 'acceptcnt',
    submit_count: 'submitcnt',
};

const sortKey = computed(() => (props.filters.rank ? (rankToKey[props.filters.rank] ?? 'id') : 'id'));
const sortDirection = computed<'asc' | 'desc'>(() => (props.filters.order === 'desc' ? 'desc' : 'asc'));
const hasFilters = computed(() => Boolean(props.filters.key || props.filters.diff || props.filters.caid || category.value));

const pluginNames = ['评测插件', '简单对比', '逐字节对比', '答案 + 插件', '答案 + 对比'];
const pluginShort = ['插件', '简单', '逐字节', '答案 + 插件', '答案 + 对比'];

function pluginName(value: number) {
    return pluginNames[value] ?? `插件 ${value}`;
}

function pluginLabel(value: number) {
    return pluginShort[value] ?? String(value);
}

function rate(row: ProblemRow) {
    if (!row.submit_count) return '—';
    return `${((row.accept_count / row.submit_count) * 100).toFixed(2)}%`;
}

function limit(ms: number) {
    const seconds = ms / 1000;
    return `${Number.isInteger(seconds) ? seconds : seconds.toFixed(2)} s`;
}

function params() {
    const next: Record<string, string> = {};
    if (keyword.value.trim()) next.key = keyword.value.trim();
    if (difficulty.value) next.diff = difficulty.value;
    if (category.value) next.caid = category.value;
    if (props.filters.rank && props.filters.order) {
        next.rank = props.filters.rank;
        next.order = props.filters.order;
    }
    return next;
}

function search(extra: Record<string, string> = {}) {
    router.get('/problems', { ...params(), ...extra }, { preserveScroll: true, preserveState: true });
}

function reset() {
    keyword.value = '';
    difficulty.value = '';
    category.value = '';
    router.get('/problems', {}, { preserveScroll: true, preserveState: true });
}

function onSort(payload: { key: string; direction: 'asc' | 'desc' }) {
    search({ rank: keyToRank[payload.key] ?? payload.key, order: payload.direction });
}
</script>

<template>
    <AppLayout>
        <PageHeader title="题目" description="按难度、分类和通过率检索题库。">
            <template #meta>
                <p v-if="problems.total !== undefined" class="tnum mt-1 text-xs text-muted">
                    共 {{ problems.total }} 道题
                    <template v-if="problems.from && problems.to">· 当前 {{ problems.from }}–{{ problems.to }}</template>
                </p>
            </template>
            <template #actions>
                <Link v-if="canCreate" href="/problems/create" class="btn btn-primary">
                    <Icon name="plus" :size="15" />
                    新建题目
                </Link>
                <Link v-if="canCreate" href="/problems/import" class="btn btn-secondary">
                    <Icon name="file" :size="15" />
                    导入 XML
                </Link>
                <Link href="/problems/random" class="btn btn-ghost">
                    <Icon name="spark" :size="15" />
                    随机一题
                </Link>
            </template>
        </PageHeader>

        <form class="mb-4 flex flex-wrap items-end gap-2 sm:gap-3" role="search" aria-label="筛选题目" @submit.prevent="search()">
            <Field label="难度" class="min-w-0 w-full sm:w-36">
                <Select v-model="difficulty" name="diff" placeholder="全部难度" :options="difficultyOptions" />
            </Field>
            <Field label="分类" class="min-w-0 w-full sm:w-44">
                <Select v-model="category" name="caid" placeholder="全部分类" :options="categoryOptions" />
            </Field>
            <Field label="关键词" class="min-w-0 w-full sm:w-64">
                <Input v-model="keyword" name="key" type="search" placeholder="PID / 标题 / 文件名" />
            </Field>
            <Button type="submit" variant="secondary" icon="filter" class="self-end">检索</Button>
            <Button v-if="hasFilters" type="button" variant="ghost" icon="refresh" class="self-end" @click="reset">重置</Button>
        </form>

        <DataTable
            :columns="columns"
            :rows="problems.data"
            :row-key="(row: ProblemRow) => row.id"
            :sort-key="sortKey"
            :sort-direction="sortDirection"
            caption="题目列表"
            empty-title="没有匹配的题目"
            empty-description="调整难度、分类或关键词后再试，也可以随机挑一道题。"
            @sort-change="onSort"
        >
            <template #cell-id="{ row }">
                <span class="tnum text-faint">{{ row.id }}</span>
            </template>
            <template #cell-name="{ row }">
                <div class="flex min-w-[14rem] flex-wrap items-center gap-x-2 gap-y-1">
                    <Link :href="`/problems/${row.id}`" class="font-medium">{{ row.name }}</Link>
                    <Badge v-if="!row.submittable" variant="warn" size="sm">待审核</Badge>
                    <Link v-if="canEdit" :href="`/problems/${row.id}/edit`" class="text-xs font-normal text-muted">
                        编辑
                    </Link>
                </div>
            </template>
            <template #cell-filename="{ row }">
                <code class="text-xs">{{ row.filename }}</code>
            </template>
            <template #cell-time_limit="{ row }">{{ limit(row.time_limit) }}</template>
            <template #cell-memory_limit="{ row }">{{ row.memory_limit ?? 128 }} MB</template>
            <template #cell-difficulty="{ row }">
                <span class="tnum">{{ row.difficulty }}</span>
            </template>
            <template #cell-plugin="{ row }">
                <span :title="pluginName(row.plugin)">{{ pluginLabel(row.plugin) }}</span>
            </template>
            <template #cell-accept_count="{ row }">
                <span class="tnum">{{ row.accept_count }}</span>
            </template>
            <template #cell-submit_count="{ row }">
                <span class="tnum">{{ row.submit_count }}</span>
            </template>
            <template #cell-rate="{ row }">
                <span class="tnum">{{ rate(row) }}</span>
            </template>
        </DataTable>

        <Pagination v-if="problems.links.length > 3" class="mt-4" :links="problems.links" aria-label="题目分页" />
    </AppLayout>
</template>
