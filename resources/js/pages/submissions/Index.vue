<script setup lang="ts">
import { Link, router } from '@inertiajs/vue3';
import { computed, ref } from 'vue';
import AppLayout from '../../layouts/AppLayout.vue';
import Badge from '../../components/ui/Badge.vue';
import Button from '../../components/ui/Button.vue';
import DataTable from '../../components/ui/DataTable.vue';
import Field from '../../components/ui/Field.vue';
import Input from '../../components/ui/Input.vue';
import PageHeader from '../../components/ui/PageHeader.vue';
import Pagination from '../../components/ui/Pagination.vue';
import Select from '../../components/ui/Select.vue';
import { isAccepted, letterMeta, resultLetters, resultSummary } from '../../lib/result';

type SubmissionRow = {
    id: number;
    score: number;
    accepted: number;
    language: number;
    runtime: number;
    memory: number;
    result?: string | null;
    problem?: { id: number; name: string };
    user?: { id: number; name: string; username: string };
};
type Column = { key: string; label: string; align?: 'left' | 'center' | 'right'; width?: string; sortable?: boolean };

const props = defineProps<{
    submissions: {
        data: SubmissionRow[];
        links: { url: string | null; label: string; active: boolean }[];
        total?: number;
        from?: number | null;
        to?: number | null;
    };
    filters: {
        uid?: number | null;
        pid?: number | null;
        language?: number | null;
        display?: string | null;
        result?: string | null;
    };
}>();

const uid = ref(props.filters.uid == null ? '' : String(props.filters.uid));
const pid = ref(props.filters.pid == null ? '' : String(props.filters.pid));
const language = ref(props.filters.language == null ? '' : String(props.filters.language));
const display = ref(props.filters.display === 'ac' ? 'ac' : 'all');
const result = ref(props.filters.result ?? '');
const hasFilters = computed(
    () =>
        Boolean(uid.value.trim() || pid.value.trim() || language.value || result.value.trim()) ||
        display.value !== 'all',
);

const columns: Column[] = [
    { key: 'id', label: 'SID', width: '90px' },
    { key: 'problem', label: '题目' },
    { key: 'user', label: '用户' },
    { key: 'result', label: '结果' },
    { key: 'score', label: '得分', align: 'right', width: '72px' },
    { key: 'language', label: '语言', width: '88px' },
    { key: 'runtime', label: '用时', align: 'right' },
    { key: 'memory', label: '内存', align: 'right' },
];

const languageOptions = [
    { label: 'C++', value: '2' },
    { label: 'C', value: '1' },
    { label: 'Pascal', value: '0' },
    { label: 'Python', value: '4' },
];
const displayOptions = [
    { label: '全部结果', value: 'all' },
    { label: '仅通过', value: 'ac' },
];

type LetterGroup = { letter: string; count: number };

/** The protocol letter block may wrap every 20 points, so read consecutive letter-only lines. */
function protocolLetters(value?: string | null): string[] {
    const letters: string[] = [];
    for (const line of (value ?? '').split('\n')) {
        const trimmed = line.trim();
        if (!trimmed) {
            if (letters.length) break;
            continue;
        }
        if (!/^[AWTMERCDNP]+$/i.test(trimmed)) break;
        letters.push(...resultLetters(trimmed));
    }
    return letters;
}

function letterGroups(value?: string | null): LetterGroup[] {
    const counts = new Map<string, number>();
    for (const letter of protocolLetters(value)) {
        counts.set(letter, (counts.get(letter) ?? 0) + 1);
    }
    return Array.from(counts, ([letter, count]) => ({ letter, count }));
}

function lang(id: number) {
    return ({ 0: 'Pascal', 1: 'C', 2: 'C++', 3: 'Answer', 4: 'Python' } as Record<number, string>)[id] ?? String(id);
}

function userLabel(user?: { name: string; username: string } | null) {
    return user?.name || user?.username || '已注销用户';
}

function search() {
    const params: Record<string, string> = {};
    if (uid.value.trim()) params.uid = uid.value.trim();
    if (pid.value.trim()) params.pid = pid.value.trim();
    if (language.value) params.language = language.value;
    if (display.value !== 'all') params.display = display.value;
    if (result.value.trim()) params.result = result.value.trim();
    router.get('/submissions', params, { preserveScroll: true, preserveState: true });
}

function reset() {
    uid.value = '';
    pid.value = '';
    language.value = '';
    display.value = 'all';
    result.value = '';
    router.get('/submissions', {}, { preserveScroll: true, preserveState: true });
}
</script>

<template>
    <AppLayout>
        <PageHeader title="评测记录" description="按用户、题目、语言与结果筛选全站提交。" eyebrow="记录">
            <template #meta>
                <p v-if="submissions.total !== undefined" class="tnum mt-1 text-xs text-muted">
                    共 {{ submissions.total }} 条记录
                    <template v-if="submissions.from && submissions.to">· 当前 {{ submissions.from }}–{{ submissions.to }}</template>
                </p>
            </template>
        </PageHeader>

        <form class="mb-4 flex flex-wrap items-end gap-2 sm:gap-3" role="search" aria-label="筛选评测记录" @submit.prevent="search()">
            <Field label="用户 UID" class="min-w-0 w-full sm:w-28">
                <Input v-model="uid" name="uid" inputmode="numeric" placeholder="UID" />
            </Field>
            <Field label="题目 PID" class="min-w-0 w-full sm:w-28">
                <Input v-model="pid" name="pid" inputmode="numeric" placeholder="PID" />
            </Field>
            <Field label="语言" class="min-w-0 w-full sm:w-36">
                <Select v-model="language" name="language" placeholder="全部语言" :options="languageOptions" />
            </Field>
            <Field label="通过状态" class="min-w-0 w-full sm:w-36">
                <Select v-model="display" name="display" :options="displayOptions" />
            </Field>
            <Field label="结果关键词" class="min-w-0 w-full sm:w-44">
                <Input v-model="result" name="result" type="search" placeholder="Accepted / WA" />
            </Field>
            <Button type="submit" variant="secondary" icon="filter" class="self-end">检索</Button>
            <Button v-if="hasFilters" type="button" variant="ghost" icon="refresh" class="self-end" @click="reset">重置</Button>
        </form>

        <DataTable
            :columns="columns"
            :rows="submissions.data"
            :row-key="(row: SubmissionRow) => row.id"
            dense
            caption="评测记录"
            empty-title="没有匹配的提交"
            empty-description="调整筛选条件后再试，或去题库挑一道题提交。"
        >
            <template #cell-id="{ row }">
                <Link :href="`/submissions/${row.id}`" class="tnum">#{{ row.id }}</Link>
            </template>
            <template #cell-problem="{ row }">
                <Link v-if="row.problem" :href="`/problems/${row.problem.id}`">{{ row.problem.name }}</Link>
                <span v-else class="text-faint">—</span>
            </template>
            <template #cell-user="{ row }">
                <Link v-if="row.user" :href="`/users/${row.user.id}`">{{ userLabel(row.user) }}</Link>
                <span v-else class="text-faint">—</span>
            </template>
            <template #cell-result="{ row }">
                <div v-if="letterGroups(row.result).length" class="flex flex-wrap items-center gap-1">
                    <Badge
                        v-for="group in letterGroups(row.result)"
                        :key="group.letter"
                        :variant="letterMeta(group.letter).tone"
                        size="sm"
                        :title="letterMeta(group.letter).title"
                    >
                        {{ letterMeta(group.letter).label }}{{ group.count > 1 ? ` ×${group.count}` : '' }}
                    </Badge>
                </div>
                <span
                    v-else
                    class="inline-block max-w-[16rem] truncate align-middle text-muted"
                    :title="row.result ?? ''"
                >
                    {{ row.result ? resultSummary(row.result) : '评测中' }}
                </span>
            </template>
            <template #cell-score="{ row }">
                <span class="tnum" :class="isAccepted(row.result, row.accepted) ? 'text-success' : ''">{{ row.score }}</span>
            </template>
            <template #cell-language="{ row }">{{ lang(row.language) }}</template>
            <template #cell-runtime="{ row }">
                <span class="tnum">{{ (row.runtime / 1000).toFixed(3) }} s</span>
            </template>
            <template #cell-memory="{ row }">
                <span class="tnum">{{ (row.memory / 1024).toFixed(2) }} MB</span>
            </template>
        </DataTable>

        <Pagination v-if="submissions.links.length > 3" class="mt-4" :links="submissions.links" aria-label="记录分页" />
    </AppLayout>
</template>
