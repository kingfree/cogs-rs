<script setup lang="ts">
import { Link } from '@inertiajs/vue3';
import AppLayout from '../layouts/AppLayout.vue';
import Alert from '../components/ui/Alert.vue';
import Badge from '../components/ui/Badge.vue';
import Card from '../components/ui/Card.vue';
import DataTable from '../components/ui/DataTable.vue';
import EmptyState from '../components/ui/EmptyState.vue';
import Icon from '../components/ui/Icon.vue';
import MarkdownView from '../components/MarkdownView.vue';
import PageHeader from '../components/ui/PageHeader.vue';
import ResultLetters from '../components/ui/ResultLetters.vue';
import { isAccepted, letterGroups, resultSummary } from '../lib/result';
import { formatTime, userLabel } from '../lib/text';

type Problem = { id: number; name: string; filename: string; accept_count: number; submit_count: number };
type Submission = {
    id: number;
    score: number;
    result?: string | null;
    accepted: number;
    problem?: { id: number; name: string };
    user?: { id: number; name: string; username: string };
};
type CmsPage = { id: number; title: string };
type Round = { id: number; start_time: number; end_time: number; series?: { name: string } };
type RankUser = { id: number; name: string; username: string; grade: number; accepted: number };
type Column = { key: string; label: string; align?: 'left' | 'center' | 'right'; width?: string; sortable?: boolean };

defineProps<{
    siteName: string;
    bulletin?: string | null;
    indexHead?: string | null;
    indexHtml?: string | null;
    problems: Problem[];
    submissions: Submission[];
    pages: CmsPage[];
    contests: Round[];
    rank: RankUser[];
    pending: Problem[];
    now: number;
}>();

const problemColumns: Column[] = [
    { key: 'id', label: 'PID', width: '82px' },
    { key: 'name', label: '标题' },
    { key: 'accept_count', label: '通过', align: 'right' },
];

const submissionColumns: Column[] = [
    { key: 'id', label: 'SID', width: '82px' },
    { key: 'problem', label: '题目' },
    { key: 'user', label: '用户' },
    { key: 'score', label: '得分', align: 'right', width: '72px' },
    { key: 'result', label: '结果' },
];

function contestStatus(round: Round, now: number): { label: string; variant: 'info' | 'success' | 'neutral' } {
    if (now < round.start_time) return { label: '未开始', variant: 'info' };
    if (now < round.end_time) return { label: '进行中', variant: 'success' };
    return { label: '已结束', variant: 'neutral' };
}

const when = (ts: number) => formatTime(ts, { month: '2-digit', day: '2-digit', hour: '2-digit', minute: '2-digit' });
</script>

<template>
    <AppLayout>
        <PageHeader :title="siteName" description="文件输入输出评测 · 自豪地采用 Laravel Rust" eyebrow="首页">
            <template #actions>
                <Link href="/problems" class="btn btn-primary">
                    <Icon name="book" :size="15" />
                    浏览题库
                </Link>
                <Link href="/problems/random" class="btn btn-secondary">
                    <Icon name="spark" :size="15" />
                    随机一题</Link
                >
                <Link href="/submissions" class="btn btn-ghost">
                    <Icon name="terminal" :size="15" />
                    全部记录
                </Link>
            </template>
        </PageHeader>

        <Card v-if="bulletin || indexHead || indexHtml" title="公告" class="mb-6">
            <div class="space-y-3 text-sm">
                <MarkdownView v-if="bulletin" :source="bulletin" />
                <MarkdownView v-if="indexHead" :source="indexHead" />
                <MarkdownView v-if="indexHtml" :source="indexHtml" />
            </div>
        </Card>

        <Alert v-if="pending.length" variant="warn" title="待审核题目" class="mb-6">
            <p class="mb-2">这些题目尚未开放提交，审核通过后才会出现在题库列表中。</p>
            <ul class="space-y-1">
                <li v-for="problem in pending" :key="problem.id">
                    <Link :href="`/problems/${problem.id}`" class="text-accent hover:underline">
                        P{{ problem.id }} · {{ problem.name }}
                    </Link>
                    <Link :href="`/problems/${problem.id}/edit`" class="ml-2 text-xs text-muted hover:underline"
                        >编辑</Link
                    >
                </li>
            </ul>
        </Alert>

        <div class="grid gap-6 lg:grid-cols-[minmax(0,1fr)_300px]">
            <div class="min-w-0 space-y-6">
                <section class="space-y-3">
                    <div class="flex flex-wrap items-center justify-between gap-2">
                        <div>
                            <h2 class="text-[17px] font-semibold leading-snug">最新题目</h2>
                            <p class="text-xs text-muted">最近开放的 {{ problems.length }} 道题</p>
                        </div>
                        <Link href="/problems" class="text-sm text-accent hover:underline">全部题目</Link>
                    </div>
                    <DataTable
                        :columns="problemColumns"
                        :rows="problems"
                        :row-key="(row: Problem) => row.id"
                        dense
                        caption="最新题目"
                        empty-title="暂无开放题目"
                        empty-description="题库还没有可提交的题目，稍后再来看看。"
                    >
                        <template #cell-id="{ row }">
                            <span class="tnum text-faint">{{ row.id }}</span>
                        </template>
                        <template #cell-name="{ row }">
                            <Link :href="`/problems/${row.id}`">{{ row.name }}</Link>
                        </template>
                        <template #cell-accept_count="{ row }">
                            <span class="tnum">{{ row.accept_count }}/{{ row.submit_count }}</span>
                        </template>
                    </DataTable>
                </section>

                <section class="space-y-3">
                    <div class="flex flex-wrap items-center justify-between gap-2">
                        <div>
                            <h2 class="text-[17px] font-semibold leading-snug">最近提交</h2>
                            <p class="text-xs text-muted">评测队列的最新动态</p>
                        </div>
                        <Link href="/submissions" class="text-sm text-accent hover:underline">全部记录</Link>
                    </div>
                    <DataTable
                        :columns="submissionColumns"
                        :rows="submissions"
                        :row-key="(row: Submission) => row.id"
                        dense
                        caption="最近提交"
                        empty-title="还没有提交"
                        empty-description="登录后挑一道题提交，记录会出现在这里。"
                    >
                        <template #cell-id="{ row }">
                            <Link :href="`/submissions/${row.id}`" class="tnum">#{{ row.id }}</Link>
                        </template>
                        <template #cell-problem="{ row }">
                            <Link v-if="row.problem" :href="`/problems/${row.problem.id}`">{{ row.problem.name }}</Link>
                            <span v-else class="text-faint">—</span>
                        </template>
                        <template #cell-user="{ row }">
                            <Link v-if="row.user" :href="`/users/${row.user.id}`">{{
                                userLabel(row.user, '未知用户')
                            }}</Link>
                            <span v-else class="text-faint">—</span>
                        </template>
                        <template #cell-score="{ row }">
                            <span class="tnum" :class="isAccepted(row.result, row.accepted) ? 'text-success' : ''">{{
                                row.score
                            }}</span>
                        </template>
                        <template #cell-result="{ row }">
                            <ResultLetters
                                v-if="letterGroups(row.result).length"
                                :result="row.result"
                                class="gap-1"
                                size="sm"
                            />
                            <span
                                v-else
                                class="inline-block max-w-[14rem] truncate align-middle text-muted"
                                :title="row.result ?? ''"
                            >
                                {{ row.result ? resultSummary(row.result) : '评测中' }}
                            </span>
                        </template>
                    </DataTable>
                </section>
            </div>

            <aside class="space-y-4">
                <Card title="用户排名" description="按积分排序">
                    <ol v-if="rank.length" class="space-y-2 text-sm">
                        <li
                            v-for="(user, index) in rank"
                            :key="user.id"
                            class="flex items-baseline justify-between gap-2"
                        >
                            <span class="flex min-w-0 items-baseline gap-2">
                                <span class="tnum w-5 shrink-0 text-xs text-faint">{{ index + 1 }}</span>
                                <Link :href="`/users/${user.id}`" class="truncate hover:underline">{{
                                    userLabel(user, '未知用户')
                                }}</Link>
                            </span>
                            <span class="tnum shrink-0 text-xs text-muted">{{ user.grade }} / {{ user.accepted }}</span>
                        </li>
                    </ol>
                    <EmptyState v-else compact title="暂无排名" description="还没有用户积分数据。" />
                </Card>

                <Card title="比赛" description="未来两小时与进行中的场次">
                    <ul v-if="contests.length" class="space-y-3 text-sm">
                        <li
                            v-for="round in contests"
                            :key="round.id"
                            class="flex flex-wrap items-center justify-between gap-2"
                        >
                            <div class="min-w-0">
                                <Link :href="`/contests/${round.id}`" class="block truncate hover:underline">
                                    {{ round.series?.name || `比赛 ${round.id}` }}
                                </Link>
                                <p class="text-xs text-faint">{{ when(round.start_time) }} 开始</p>
                            </div>
                            <Badge :variant="contestStatus(round, now).variant" size="sm" dot>
                                {{ contestStatus(round, now).label }}
                            </Badge>
                        </li>
                    </ul>
                    <EmptyState v-else compact title="暂无比赛安排" description="近期没有进行中的比赛。" />
                </Card>

                <Card title="页面" description="公告与站点文档">
                    <ul v-if="pages.length" class="space-y-2 text-sm">
                        <li v-for="item in pages" :key="item.id">
                            <Link :href="`/pages/${item.id}`" class="hover:underline">{{ item.title }}</Link>
                        </li>
                    </ul>
                    <EmptyState v-else compact title="暂无页面" description="站点还没有发布任何公告页面。" />
                </Card>
            </aside>
        </div>
    </AppLayout>
</template>
