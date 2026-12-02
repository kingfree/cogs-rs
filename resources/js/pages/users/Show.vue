<script setup lang="ts">
import { Link } from '@inertiajs/vue3';
import { computed, ref } from 'vue';
import AppLayout from '../../layouts/AppLayout.vue';
import Badge from '../../components/ui/Badge.vue';
import Button from '../../components/ui/Button.vue';
import Card from '../../components/ui/Card.vue';
import DataTable from '../../components/ui/DataTable.vue';
import EmptyState from '../../components/ui/EmptyState.vue';
import Gravatar from '../../components/Gravatar.vue';
import PageHeader from '../../components/ui/PageHeader.vue';
import { isAccepted, resultSummary } from '../../lib/result';

type ProblemRef = { id: number; name: string; filename: string; difficulty: number };
type SubmissionRow = {
    id: number;
    score: number;
    accepted?: number;
    result?: string | null;
    submitted_at?: number | null;
    problem?: ProblemRef | null;
};
type RoundRef = { id: number; series_id: number; start_time: number; end_time: number; show_score: number };
type ContestScoreRow = {
    id: number;
    round_id: number;
    problem_id: number;
    score: number;
    submitted_at?: number | null;
    round?: RoundRef | null;
};

const props = defineProps<{
    user: {
        id: number;
        name: string;
        username: string;
        memo?: string | null;
        real_name?: string | null;
        grade: number;
        accepted: number;
        submitted: number;
        email: string;
        wallpaper?: string | null;
        registered_at?: number | null;
    };
    submissions: SubmissionRow[];
    solved: ProblemRef[];
    contestScores: ContestScoreRow[];
    isSelf: boolean;
    canEditUser?: boolean;
    canViewUser?: boolean;
}>();

const canViewUser = computed(() => Boolean(props.canViewUser));
const displayName = computed(() => props.user.name || props.user.username);

const rate = computed(() => {
    if (!props.user.submitted) return '0%';
    return ((props.user.accepted / props.user.submitted) * 100).toFixed(2) + '%';
});

/* AC 数量可能上百：默认只铺前 60 个，展开是用户主动行为。 */
const solvedExpanded = ref(false);
const solvedLimit = 60;
const visibleSolved = computed(() =>
    solvedExpanded.value ? props.solved : props.solved.slice(0, solvedLimit),
);

const registeredAt = computed(() =>
    props.user.registered_at ? new Date(props.user.registered_at * 1000).toLocaleDateString() : '',
);

function when(ts?: number | null) {
    if (!ts) return '—';
    return new Date(ts * 1000).toLocaleString();
}

const submissionColumns = [
    { key: 'id', label: 'SID', width: '86px' },
    { key: 'problem', label: '题目' },
    { key: 'score', label: '得分', align: 'right' as const, width: '76px' },
    { key: 'result', label: '结果', width: '150px' },
    { key: 'submitted_at', label: '时间', align: 'right' as const, width: '172px' },
];

const contestColumns = [
    { key: 'round', label: '比赛', width: '120px' },
    { key: 'problem', label: '题目' },
    { key: 'score', label: '得分', align: 'right' as const, width: '76px' },
    { key: 'submitted_at', label: '提交时间', align: 'right' as const, width: '172px' },
];
</script>

<template>
    <AppLayout>
        <PageHeader :title="displayName" eyebrow="Profile" :description="'@' + user.username + ' · UID ' + user.id">
            <template #meta>
                <div class="mt-2 flex flex-wrap items-center gap-2 text-xs text-muted">
                    <Gravatar v-if="canViewUser" :email="user.email" :size="22" />
                    <Badge variant="accent">积分 {{ user.grade }}</Badge>
                    <Badge variant="neutral">通过 {{ user.accepted }}</Badge>
                    <Badge variant="neutral">提交 {{ user.submitted }}</Badge>
                    <Badge variant="outline">通过率 {{ rate }}</Badge>
                    <span v-if="registeredAt">注册于 {{ registeredAt }}</span>
                </div>
            </template>
            <template #actions>
                <Link v-if="isSelf" href="/settings" class="btn btn-secondary">账号设置</Link>
                <Link v-if="canEditUser" :href="'/admin/users/' + user.id + '/edit'" class="btn btn-primary">编辑用户</Link>
            </template>
        </PageHeader>

        <div
            v-if="user.wallpaper"
            class="mb-6 h-24 rounded-cogs-lg border border-line bg-surface-2 bg-cover bg-center"
            :style="{ backgroundImage: 'url(' + user.wallpaper + ')' }"
            role="img"
            :aria-label="displayName + ' 的个性化壁纸'"
        />

        <div class="grid gap-6 lg:grid-cols-[minmax(0,1fr)_300px]">
            <div class="space-y-6">
                <Card title="个人介绍">
                    <pre v-if="user.memo" class="whitespace-pre-wrap break-words font-sans text-sm leading-relaxed text-ink">{{ user.memo }}</pre>
                    <p v-else class="text-sm text-muted">这个用户还没有填写个人介绍。</p>
                </Card>

                <Card title="已解决题目" :description="solved.length ? '共 ' + solved.length + ' 道题通过' : undefined">
                    <template v-if="solved.length > solvedLimit" #actions>
                        <Button variant="ghost" size="sm" @click="solvedExpanded = !solvedExpanded">
                            {{ solvedExpanded ? '收起' : '显示全部' }}
                        </Button>
                    </template>
                    <div v-if="solved.length" class="grid gap-2 sm:grid-cols-2 xl:grid-cols-3">
                        <Link
                            v-for="problem in visibleSolved"
                            :key="problem.id"
                            :href="'/problems/' + problem.id"
                            class="flex min-w-0 items-center gap-2 rounded-cogs border border-line px-2.5 py-2 text-sm transition-colors hover:border-accent-line hover:bg-accent-soft"
                        >
                            <span class="tnum flex-none text-xs text-faint">P{{ problem.id }}</span>
                            <span class="min-w-0 truncate">{{ problem.name }}</span>
                        </Link>
                    </div>
                    <EmptyState
                        v-else
                        compact
                        icon="book"
                        title="还没有通过任何题目"
                        description="通过一道题后，题目会出现在这里，可按题目名快速回看。"
                    />
                    <p v-if="solved.length > visibleSolved.length" class="mt-3 text-xs text-faint">
                        当前显示前 {{ visibleSolved.length }} 道，共 {{ solved.length }} 道；点右上角可展开。
                    </p>
                </Card>

                <section class="space-y-3">
                    <div class="min-w-0">
                        <h2 class="text-sm font-semibold text-ink">比赛成绩</h2>
                        <p class="text-xs text-muted">
                            {{ contestScores.length ? '最近 ' + contestScores.length + ' 条 compscore 记录' : '还没有比赛成绩记录' }}
                        </p>
                    </div>
                    <DataTable
                        :columns="contestColumns"
                        :rows="contestScores"
                        row-key="id"
                        empty-title="还没有比赛成绩"
                        empty-description="参加比赛并提交后，成绩会记录在这里。"
                        caption="最近比赛成绩"
                    >
                        <template #cell-round="{ row }">
                            <Link :href="'/contests/' + row.round_id" class="text-accent hover:underline">
                                #{{ row.round_id }}
                            </Link>
                        </template>
                        <template #cell-problem="{ row }">
                            <Link :href="'/problems/' + row.problem_id" class="text-ink hover:text-accent">
                                <span class="tnum text-faint">P{{ row.problem_id }}</span>
                            </Link>
                        </template>
                        <template #cell-score="{ row }">
                            <span class="tnum font-medium">{{ row.score }}</span>
                        </template>
                        <template #cell-submitted_at="{ row }">
                            <span class="tnum text-xs text-muted">{{ when(row.submitted_at) }}</span>
                        </template>
                    </DataTable>
                </section>

                <section class="space-y-3">
                    <div class="min-w-0">
                        <h2 class="text-sm font-semibold text-ink">最近提交</h2>
                        <p class="text-xs text-muted">
                            {{ submissions.length ? '最近 ' + submissions.length + ' 条提交' : '还没有提交记录' }}
                        </p>
                    </div>
                    <DataTable
                        :columns="submissionColumns"
                        :rows="submissions"
                        row-key="id"
                        empty-title="还没有提交记录"
                        empty-description="在题目页提交代码后，最近 20 条记录会显示在这里。"
                        caption="最近提交"
                    >
                        <template #cell-id="{ row }">
                            <Link :href="'/submissions/' + row.id" class="tnum text-accent hover:underline">{{ row.id }}</Link>
                        </template>
                        <template #cell-problem="{ row }">
                            <Link v-if="row.problem" :href="'/problems/' + row.problem.id" class="text-ink hover:text-accent">
                                <span class="tnum text-faint">P{{ row.problem.id }}</span>
                                {{ row.problem.name }}
                            </Link>
                            <span v-else class="text-faint">已删除的题目</span>
                        </template>
                        <template #cell-score="{ row }">
                            <span class="tnum">{{ row.score }}</span>
                        </template>
                        <template #cell-result="{ row }">
                            <Badge :variant="isAccepted(row.result, row.accepted) ? 'success' : 'neutral'">
                                {{ resultSummary(row.result) }}
                            </Badge>
                        </template>
                        <template #cell-submitted_at="{ row }">
                            <span class="tnum text-xs text-muted">{{ when(row.submitted_at) }}</span>
                        </template>
                    </DataTable>
                </section>
            </div>

            <aside class="space-y-4">
                <Card title="统计" padding="sm">
                    <dl class="space-y-2 text-sm">
                        <div class="flex items-center justify-between gap-3">
                            <dt class="text-muted">积分</dt>
                            <dd class="tnum font-medium">{{ user.grade }}</dd>
                        </div>
                        <div class="flex items-center justify-between gap-3">
                            <dt class="text-muted">通过</dt>
                            <dd class="tnum">{{ user.accepted }}</dd>
                        </div>
                        <div class="flex items-center justify-between gap-3">
                            <dt class="text-muted">提交</dt>
                            <dd class="tnum">{{ user.submitted }}</dd>
                        </div>
                        <div class="flex items-center justify-between gap-3">
                            <dt class="text-muted">通过率</dt>
                            <dd class="tnum">{{ rate }}</dd>
                        </div>
                        <div class="flex items-center justify-between gap-3">
                            <dt class="text-muted">已解决</dt>
                            <dd class="tnum">{{ solved.length }}</dd>
                        </div>
                    </dl>
                </Card>

                <Card title="账号信息" padding="sm">
                    <dl class="space-y-2 text-sm">
                        <div class="flex items-center justify-between gap-3">
                            <dt class="text-muted">UID</dt>
                            <dd class="tnum">{{ user.id }}</dd>
                        </div>
                        <div class="flex items-center justify-between gap-3">
                            <dt class="text-muted">用户名</dt>
                            <dd class="truncate">@{{ user.username }}</dd>
                        </div>
                        <div v-if="registeredAt" class="flex items-center justify-between gap-3">
                            <dt class="text-muted">注册时间</dt>
                            <dd class="tnum text-xs">{{ registeredAt }}</dd>
                        </div>
                        <div v-if="canViewUser" class="flex items-center justify-between gap-3">
                            <dt class="text-muted">真实姓名</dt>
                            <dd class="truncate">{{ user.real_name || '未填写' }}</dd>
                        </div>
                        <div v-if="canViewUser" class="flex items-center justify-between gap-3">
                            <dt class="text-muted">邮箱</dt>
                            <dd class="truncate text-xs">{{ user.email }}</dd>
                        </div>
                    </dl>
                    <p v-if="!canViewUser" class="mt-3 text-xs text-faint">真实姓名与邮箱需要用户查看权限；当前只展示公开资料。</p>
                </Card>
            </aside>
        </div>
    </AppLayout>
</template>
