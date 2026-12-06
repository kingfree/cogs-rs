<script setup lang="ts">
import { Link, usePage } from '@inertiajs/vue3';
import { computed, ref } from 'vue';
import AppLayout from '../../layouts/AppLayout.vue';
import Badge from '../../components/ui/Badge.vue';
import DataTable from '../../components/ui/DataTable.vue';
import Field from '../../components/ui/Field.vue';
import Input from '../../components/ui/Input.vue';
import PageHeader from '../../components/ui/PageHeader.vue';
import Pagination from '../../components/ui/Pagination.vue';
import Select from '../../components/ui/Select.vue';

const canManage = Boolean(usePage().props.canManage);

type Round = {
    id: number;
    start_time: number;
    end_time: number;
    intro?: string | null;
    show_score: number;
    series?: { name: string } | null;
};

const props = defineProps<{
    rounds?: {
        data: Round[];
        links: { url: string | null; label: string; active: boolean }[];
        total?: number;
        current_page?: number;
        last_page?: number;
    } | null;
    recent?: Round[];
    now: number;
}>();

type StatusKey = 'upcoming' | 'running' | 'ended';

const isRecent = computed(() => !props.rounds);
const rows = computed<Round[]>(() => props.rounds?.data ?? props.recent ?? []);
const total = computed(() => props.rounds?.total ?? rows.value.length);
const paginationLinks = computed(() => props.rounds?.links ?? []);

const keyword = ref('');
const state = ref('all');

const stateOptions = [
    { label: '全部状态', value: 'all' },
    { label: '未开始', value: 'upcoming' },
    { label: '进行中', value: 'running' },
    { label: '已结束', value: 'ended' },
];

const statusLabels: Record<StatusKey, string> = { upcoming: '未开始', running: '进行中', ended: '已结束' };

function statusKey(round: Round): StatusKey {
    if (props.now < round.start_time) return 'upcoming';
    if (props.now < round.end_time) return 'running';
    return 'ended';
}

function statusVariant(round: Round): 'info' | 'warn' | 'neutral' {
    const key = statusKey(round);
    if (key === 'running') return 'warn';
    if (key === 'upcoming') return 'info';
    return 'neutral';
}

const filtered = computed(() => {
    const query = keyword.value.trim().toLowerCase();
    return rows.value.filter((round) => {
        if (state.value !== 'all' && statusKey(round) !== state.value) return false;
        if (!query) return true;
        const name = (round.series?.name ?? `比赛 ${round.id}`).toLowerCase();
        return name.includes(query) || String(round.id).includes(query);
    });
});

function scoreLabel(round: Round) {
    if (!round.show_score) return '不公布';
    const key = statusKey(round);
    if (key === 'upcoming') return '开赛后公布';
    if (key === 'running') return '赛中仅本人';
    return '已公布';
}

const hasFilter = computed(() => keyword.value.trim() !== '' || state.value !== 'all');

function resetFilters() {
    keyword.value = '';
    state.value = 'all';
}

function when(ts: number) {
    return new Date(ts * 1000).toLocaleString();
}

function roundName(round: Round) {
    return round.series?.name || `比赛 ${round.id}`;
}

const columns = [
    { key: 'name', label: '比赛' },
    { key: 'state', label: '状态', width: '96px' },
    { key: 'score', label: '成绩', width: '104px' },
    { key: 'start_time', label: '开始' },
    { key: 'end_time', label: '结束' },
    { key: 'id', label: '场次', align: 'right' as const, width: '88px' },
];
</script>

<template>
    <AppLayout>
        <PageHeader
            title="比赛"
            eyebrow="Contests"
            :description="
                isRecent
                    ? '近 7 天结束或正在进行中的场次，按开始时间倒序排列。'
                    : '按开始时间倒序排列，服务端已按你的阅读权限过滤可见场次。'
            "
        >
            <template #meta>
                <div class="mt-2 flex flex-wrap items-center gap-2 text-xs text-muted">
                    <Badge variant="neutral">{{ isRecent ? `${total} 场（最近）` : `共 ${total} 场` }}</Badge>
                    <span>当前时间 {{ when(now) }}</span>
                </div>
            </template>
            <template #actions>
                <Link v-if="isRecent" href="/contests" class="btn btn-secondary">全部比赛</Link>
                <Link v-else href="/contests/recent" class="btn btn-secondary">最近竞赛</Link>
                <template v-if="canManage">
                    <Link href="/contests/series/create" class="btn btn-ghost">添加系列</Link>
                    <Link href="/contests/rounds/create" class="btn btn-primary">添加场次</Link>
                </template>
            </template>
        </PageHeader>

        <div class="mb-3 flex flex-wrap items-end gap-2 sm:gap-3" role="search">
            <Field label="状态" class="min-w-0 w-full sm:w-40">
                <Select v-model="state" name="state" :options="stateOptions" />
            </Field>
            <Field label="关键词" class="min-w-0 w-full sm:w-64">
                <Input
                    v-model="keyword"
                    name="key"
                    type="search"
                    placeholder="比赛名称 / 场次编号"
                    autocomplete="off"
                />
            </Field>
            <Button v-if="hasFilter" variant="ghost" icon="x" class="self-end" @click="resetFilters">清空筛选</Button>
        </div>
        <p class="mb-3 text-xs text-faint">
            筛选只作用于本页已加载的 {{ rows.length }} 场比赛；跨页检索需要服务端筛选支持。
        </p>

        <DataTable
            :columns="columns"
            :rows="filtered"
            row-key="id"
            :empty-title="hasFilter ? '当前页没有符合条件的比赛' : '暂无可见的比赛'"
            :empty-description="
                hasFilter
                    ? '清空筛选或切换到其他分页；跨页检索需要服务端筛选支持。'
                    : '你的阅读权限范围内还没有排期中的比赛。'
            "
            caption="比赛列表"
        >
            <template #cell-name="{ row }">
                <Link :href="`/contests/${row.id}`" class="font-medium text-accent hover:underline">{{
                    roundName(row)
                }}</Link>
                <p v-if="row.intro" class="mt-0.5 line-clamp-1 text-xs text-faint">{{ row.intro }}</p>
            </template>
            <template #cell-state="{ row }">
                <Badge :variant="statusVariant(row)" dot>{{ statusLabels[statusKey(row)] }}</Badge>
            </template>
            <template #cell-score="{ row }">
                <Badge v-if="row.show_score" :variant="statusKey(row) === 'ended' ? 'accent' : 'outline'">
                    {{ scoreLabel(row) }}
                </Badge>
                <span v-else class="text-xs text-muted">{{ scoreLabel(row) }}</span>
            </template>
            <template #cell-start_time="{ row }">
                <span class="tnum">{{ when(row.start_time) }}</span>
            </template>
            <template #cell-end_time="{ row }">
                <span class="tnum">{{ when(row.end_time) }}</span>
            </template>
            <template #cell-id="{ row }">
                <Link :href="`/contests/${row.id}`" class="tnum text-muted hover:text-accent">#{{ row.id }}</Link>
            </template>
        </DataTable>

        <Pagination v-if="paginationLinks.length" class="mt-4" :links="paginationLinks" aria-label="比赛分页" />
    </AppLayout>
</template>
