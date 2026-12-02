<script setup lang="ts">
import { Form, Link, router, usePage } from '@inertiajs/vue3';
import { computed, onBeforeUnmount, onMounted, reactive, ref } from 'vue';
import AppLayout from '../../layouts/AppLayout.vue';
import Alert from '../../components/ui/Alert.vue';
import Badge from '../../components/ui/Badge.vue';
import Button from '../../components/ui/Button.vue';
import Card from '../../components/ui/Card.vue';
import CodeEditor from '../../components/CodeEditor.vue';
import DataTable from '../../components/ui/DataTable.vue';
import EmptyState from '../../components/ui/EmptyState.vue';
import Field from '../../components/ui/Field.vue';
import MarkdownView from '../../components/MarkdownView.vue';
import PageHeader from '../../components/ui/PageHeader.vue';
import Select from '../../components/ui/Select.vue';
import Tabs from '../../components/ui/Tabs.vue';
import { resultSummary } from '../../lib/result';

type Problem = { id: number; name: string; filename: string };
type Cell = { problem_id: number; score: number };
type RankUser = { id: number; name: string; username: string };
type RankRow = { user: RankUser; total: number; cells: Cell[] };
type ScoreRow = { id: number; score: number; problem_id: number; result?: string | null; user?: RankUser | null };

const props = defineProps<{
    round: { id: number; intro?: string | null; start_time: number; end_time: number };
    series?: { name: string; contains?: string | null } | null;
    scores: ScoreRow[];
    rank: RankRow[];
    problems: Problem[];
    now: number;
    problemIds: number[];
    showScore: boolean;
    hidden?: boolean;
    running: boolean;
    status: string;
    canSubmit: boolean;
    canEdit?: boolean;
}>();

const page = usePage();
const viewerId = computed(() => {
    const auth = page.props.auth as { id: number } | null | undefined;
    return auth ? Number(auth.id) : 0;
});

const statusLabels: Record<string, string> = { upcoming: '未开始', running: '进行中', ended: '已结束' };

function statusVariant(): 'info' | 'warn' | 'neutral' {
    if (props.status === 'running') return 'warn';
    if (props.status === 'upcoming') return 'info';
    return 'neutral';
}

const title = computed(() => props.series?.name || '比赛 ' + props.round.id);

const description = computed(() => {
    if (props.hidden) return '比赛尚未开始：题目列表与成绩在开赛后开放，本页会在开赛时自动刷新。';
    if (props.status === 'upcoming') return '比赛尚未开始；开始前服务端不会返回题目内容。';
    if (props.running) return '比赛进行中：只显示你本人的成绩，提交会同时写入比赛成绩（compscore）。';
    return '比赛已结束，完整成绩与排名已公布。';
});

const canExport = computed(
    () => !props.hidden && (Boolean(props.canEdit) || (props.showScore && props.status === 'ended')),
);

/* hidden 时本地倒计时；到点自动刷新一次，换成真正的比赛内容。 */
const elapsed = ref(0);
let timer: number | undefined;
let reloaded = false;

const remaining = computed(() => Math.max(0, props.round.start_time - props.now - elapsed.value));

const countdown = computed(() => {
    const total = remaining.value;
    const days = Math.floor(total / 86400);
    const hours = Math.floor((total % 86400) / 3600);
    const minutes = Math.floor((total % 3600) / 60);
    const seconds = total % 60;
    if (days) return days + ' 天 ' + hours + ' 小时 ' + minutes + ' 分';
    if (hours) return hours + ' 小时 ' + minutes + ' 分 ' + seconds + ' 秒';
    return minutes + ' 分 ' + seconds + ' 秒';
});

onMounted(() => {
    if (!props.hidden) return;
    timer = window.setInterval(() => {
        elapsed.value += 1;
        if (!reloaded && remaining.value <= 0) {
            reloaded = true;
            router.reload();
        }
    }, 1000);
});

onBeforeUnmount(() => {
    if (timer) window.clearInterval(timer);
});

function when(ts: number) {
    return new Date(ts * 1000).toLocaleString();
}

function roundDuration() {
    const minutes = Math.round((props.round.end_time - props.round.start_time) / 60);
    if (minutes <= 0) return '—';
    const hours = Math.floor(minutes / 60);
    const rest = minutes % 60;
    return hours ? hours + ' 小时 ' + rest + ' 分' : rest + ' 分';
}

function problemName(problemId: number) {
    return props.problems.find((problem) => problem.id === problemId)?.name ?? 'P' + problemId;
}

/* 本人成绩：赛中 scores 只含本人记录，赛后也可以按用户过滤；每题取最高分。 */
const ownBest = computed(() => {
    const map = new Map<number, { score: number; result?: string | null }>();
    if (!viewerId.value) return map;
    for (const row of props.scores) {
        if (row.user?.id !== viewerId.value) continue;
        const current = map.get(row.problem_id);
        if (!current || row.score > current.score) {
            map.set(row.problem_id, { score: row.score, result: row.result });
        }
    }
    return map;
});

const ownTotal = computed(() => [...ownBest.value.values()].reduce((sum, row) => sum + row.score, 0));

function ownScore(problemId: number) {
    return ownBest.value.get(problemId)?.score ?? null;
}

function ownResult(problemId: number) {
    return ownBest.value.get(problemId)?.result ?? null;
}
const ownRank = computed(() => {
    if (!viewerId.value) return 0;
    const index = props.rank.findIndex((row) => row.user.id === viewerId.value);
    return index < 0 ? 0 : index + 1;
});

/* 排名可能上千行：默认截断并注明总数，展开是用户主动行为。 */
const expanded = ref(false);
const rankLimit = 50;
const visibleRank = computed(() => (expanded.value ? props.rank : props.rank.slice(0, rankLimit)));
const truncated = computed(() => props.rank.length > rankLimit);

const rankColumns = computed(() => [
    { key: 'rank', label: '#', align: 'right' as const, width: '56px' },
    { key: 'user', label: '用户' },
    ...props.problems.map((problem) => ({
        key: 'p' + problem.id,
        label: 'P' + problem.id,
        align: 'right' as const,
        width: '66px',
    })),
    { key: 'total', label: '总分', align: 'right' as const, width: '76px' },
]);

/* 动态列靠显式槽名渲染：先把槽名算出来，模板里用 #[slot.name] 绑定。 */
const cellSlots = computed(() =>
    props.problems.map((problem) => ({ id: problem.id, name: 'cell-p' + problem.id })),
);

function rankKey(row: RankRow) {
    return String(row.user.id);
}

function cellText(row: RankRow, problemId: number) {
    const cell = row.cells.find((item) => item.problem_id === problemId);
    return cell ? String(cell.score) : '–';
}

const languages = [
    { label: 'C++', value: '2' },
    { label: 'C', value: '1' },
    { label: 'Pascal', value: '0' },
    { label: 'Python', value: '4' },
];

const language = reactive<Record<number, string>>({});
const source = reactive<Record<number, string>>({});
const submitTab = ref(props.problems.length ? String(props.problems[0].id) : '');

function setLanguage(problemId: number, value: string) {
    language[problemId] = value;
}

function editorLanguage(problemId: number) {
    return (
        ({ 0: 'pascal', 1: 'c', 2: 'cpp', 4: 'python' } as Record<string, string>)[
            language[problemId] ?? '2'
        ] ?? 'plaintext'
    );
}

const submitTabs = computed(() =>
    props.problems.map((problem) => ({ id: String(problem.id), label: 'P' + problem.id })),
);

function panelOf(problemId: number) {
    return 'panel-' + problemId;
}
</script>

<template>
    <AppLayout>
        <PageHeader :title="title" eyebrow="Contest" :description="description">
            <template #meta>
                <div class="mt-2 flex flex-wrap items-center gap-x-3 gap-y-2 text-xs text-muted">
                    <Badge :variant="statusVariant()" dot>{{ statusLabels[status] ?? status }}</Badge>
                    <Badge variant="outline">#{{ round.id }}</Badge>
                    <span>{{ hidden ? '题目开赛后公布' : problems.length + ' 道题' }}</span>
                    <span>开始 {{ when(round.start_time) }}</span>
                    <span>结束 {{ when(round.end_time) }}</span>
                    <span>时长 {{ roundDuration() }}</span>
                </div>
            </template>
            <template #actions>
                <Link v-if="canEdit" :href="'/contests/' + round.id + '/edit'" class="btn btn-secondary">修改场次</Link>
                <a v-if="canExport" :href="'/contests/' + round.id + '/export'" class="btn btn-secondary">导出 CSV</a>
                <Link href="/contests" class="btn btn-ghost">返回比赛</Link>
            </template>
        </PageHeader>

        <div class="grid gap-6 lg:grid-cols-[minmax(0,1fr)_300px]">
            <div class="space-y-6">
                <Card title="比赛说明">
                    <MarkdownView v-if="round.intro" :source="round.intro" />
                    <p v-else class="text-sm text-muted">本场比赛没有额外的文字说明。</p>
                </Card>

                <Card v-if="hidden" title="比赛尚未开始" description="开赛后题目列表与提交入口会自动出现。">
                    <div class="space-y-4">
                        <div class="flex flex-wrap items-baseline gap-2">
                            <span class="tnum text-3xl font-semibold tracking-tight">{{ countdown }}</span>
                            <span class="text-sm text-muted">后开始</span>
                        </div>
                        <p class="text-sm text-muted">题目与成绩在开赛前不对外公布；本页会在开赛时自动刷新一次。</p>
                        <p class="text-xs text-faint">开始时间 {{ when(round.start_time) }}</p>
                    </div>
                </Card>

                <Card v-if="!hidden" title="题目" :description="problems.length + ' 道题，按 PID 升序'">
                    <ul v-if="problems.length" class="divide-y divide-line">
                        <li
                            v-for="problem in problems"
                            :key="problem.id"
                            class="flex flex-wrap items-center justify-between gap-2 py-2.5 first:pt-0 last:pb-0"
                        >
                            <div class="min-w-0">
                                <Link :href="'/problems/' + problem.id" class="font-medium text-accent hover:underline">
                                    <span class="tnum text-faint">P{{ problem.id }}</span>
                                    {{ problem.name }}
                                </Link>
                                <p class="mt-0.5 text-xs text-faint"><code>{{ problem.filename }}</code>.in / .out</p>
                            </div>
                            <Badge v-if="ownScore(problem.id) !== null" variant="accent">我的 {{ ownScore(problem.id) }} 分</Badge>
                            <span v-else-if="!showScore && running" class="text-xs text-faint">未提交</span>
                        </li>
                    </ul>
                    <EmptyState
                        v-else
                        compact
                        icon="book"
                        title="本场还没有配置题目"
                        description="管理员可以在比赛系列的「题目列表」里填写 PID，保存后这里会显示题目。"
                    />
                </Card>

                <Card v-if="!hidden && canSubmit && problems.length" title="比赛提交" description="提交会同时写入 compscore 与本场成绩。">
                    <Tabs v-model="submitTab" :tabs="submitTabs" aria-label="选择要提交的题目">
                        <template v-for="problem in problems" :key="problem.id" #[panelOf(problem.id)]>
                            <Form
                                :action="'/problems/' + problem.id + '/submissions'"
                                method="post"
                                class="space-y-4"
                                v-slot="{ errors, processing }"
                            >
                                <input type="hidden" name="contest_id" :value="round.id" />
                                <div class="space-y-1.5">
                                    <p class="field-label">题目</p>
                                    <p class="text-sm">
                                        <span class="tnum text-faint">P{{ problem.id }}</span>
                                        {{ problem.name }}
                                    </p>
                                </div>
                                <Field label="语言">
                                    <Select
                                        name="language"
                                        :model-value="language[problem.id] ?? '2'"
                                        :options="languages"
                                        @update:model-value="setLanguage(problem.id, $event)"
                                    />
                                </Field>
                                <Field label="源代码" hint="支持直接粘贴代码；提交后由评测机编译运行。" :error="errors.source">
                                    <CodeEditor
                                        v-model="source[problem.id]"
                                        name="source"
                                        :language="editorLanguage(problem.id)"
                                        height="360px"
                                        placeholder="在这里粘贴源代码…"
                                    />
                                </Field>
                                <div class="flex justify-end">
                                    <Button type="submit" variant="primary" :loading="processing">提交</Button>
                                </div>
                            </Form>
                        </template>
                    </Tabs>
                </Card>

                <section v-if="!hidden && showScore" class="space-y-3">
                    <div class="flex flex-wrap items-start justify-between gap-2">
                        <div class="min-w-0">
                            <h2 class="text-sm font-semibold text-ink">成绩与排名</h2>
                            <p class="text-xs text-muted">
                                {{ rank.length }} 位参赛者有成绩记录，总分按每题最高分累加。
                            </p>
                        </div>
                        <Button v-if="truncated" variant="secondary" size="sm" @click="expanded = !expanded">
                            {{ expanded ? '收起' : '显示全部 ' + rank.length + ' 名' }}
                        </Button>
                    </div>
                    <p v-if="truncated" class="text-xs text-muted">
                        当前显示前 {{ visibleRank.length }} 名，共 {{ rank.length }} 名{{ expanded ? '（已展开全部）' : '；点右上角可展开' }}。
                    </p>
                    <DataTable
                        :columns="rankColumns"
                        :rows="visibleRank"
                        :row-key="rankKey"
                        empty-title="暂无成绩"
                        empty-description="本场还没有产生任何 compscore 记录。"
                        caption="比赛成绩排名"
                    >
                        <template #cell-rank="{ index }">
                            <span class="tnum text-faint">{{ index + 1 }}</span>
                        </template>
                        <template #cell-user="{ row }">
                            <Link :href="'/users/' + row.user.id" class="text-accent hover:underline">
                                {{ row.user.name || row.user.username }}
                            </Link>
                            <p class="text-xs text-faint">@{{ row.user.username }}</p>
                        </template>
                        <template v-for="slot in cellSlots" :key="slot.id" #[slot.name]="{ row }">
                            <span class="tnum">{{ cellText(row, slot.id) }}</span>
                        </template>
                        <template #cell-total="{ row }">
                            <span class="tnum font-medium">{{ row.total }}</span>
                        </template>
                    </DataTable>
                </section>

                <Card v-else-if="!hidden" title="成绩">
                    <Alert variant="info" title="赛中不公布完整成绩">
                        比赛结束前只显示你本人的成绩；结束或获得查看权限后，这里会显示完整排名与导出入口。
                    </Alert>
                    <div class="mt-4">
                        <dl v-if="ownBest.size" class="divide-y divide-line">
                            <div
                                v-for="problem in problems"
                                :key="problem.id"
                                class="flex items-center justify-between gap-3 py-2"
                            >
                                <span class="min-w-0 truncate text-sm">
                                    <span class="tnum text-faint">P{{ problem.id }}</span>
                                    {{ problemName(problem.id) }}
                                </span>
                                <span class="flex items-center gap-2">
                                    <Badge v-if="ownResult(problem.id)" size="sm" variant="neutral">
                                        {{ resultSummary(ownResult(problem.id)) }}
                                    </Badge>
                                    <span class="tnum text-sm">
                                        {{ ownScore(problem.id) !== null ? ownScore(problem.id) + ' 分' : '未提交' }}
                                    </span>
                                </span>
                            </div>
                            <div class="flex items-center justify-between gap-3 py-2 font-medium">
                                <span class="text-sm">我的总分</span>
                                <span class="tnum text-sm">{{ ownTotal }}</span>
                            </div>
                        </dl>
                        <EmptyState
                            v-else
                            compact
                            icon="terminal"
                            title="你还没有比赛成绩"
                            :description="canSubmit ? '在「比赛提交」里提交代码，成绩会实时写入本场记录。' : '比赛开始后即可提交代码。'"
                        />
                    </div>
                </Card>
            </div>

            <aside class="space-y-4">
                <Card title="比赛信息" padding="sm">
                    <dl class="space-y-2 text-sm">
                        <div class="flex items-center justify-between gap-3">
                            <dt class="text-muted">状态</dt>
                            <dd><Badge :variant="statusVariant()" dot>{{ statusLabels[status] ?? status }}</Badge></dd>
                        </div>
                        <div class="flex items-center justify-between gap-3">
                            <dt class="text-muted">场次</dt>
                            <dd class="tnum">#{{ round.id }}</dd>
                        </div>
                        <div class="flex items-center justify-between gap-3">
                            <dt class="text-muted">开始</dt>
                            <dd class="tnum text-right text-xs">{{ when(round.start_time) }}</dd>
                        </div>
                        <div class="flex items-center justify-between gap-3">
                            <dt class="text-muted">结束</dt>
                            <dd class="tnum text-right text-xs">{{ when(round.end_time) }}</dd>
                        </div>
                        <div class="flex items-center justify-between gap-3">
                            <dt class="text-muted">成绩</dt>
                            <dd>{{ showScore ? '已公布' : '赛后公布' }}</dd>
                        </div>
                    </dl>
                </Card>

                <Card v-if="!hidden" title="我的成绩" padding="sm">
                    <div v-if="viewerId" class="space-y-2 text-sm">
                        <div class="flex items-center justify-between gap-3">
                            <span class="text-muted">总分</span>
                            <span class="tnum font-medium">{{ ownTotal }}</span>
                        </div>
                        <div class="flex items-center justify-between gap-3">
                            <span class="text-muted">已拿分题目</span>
                            <span class="tnum">{{ ownBest.size }} / {{ problems.length }}</span>
                        </div>
                        <div v-if="showScore" class="flex items-center justify-between gap-3">
                            <span class="text-muted">名次</span>
                            <span class="tnum">{{ ownRank ? '第 ' + ownRank + ' 名' : '未上榜' }}</span>
                        </div>
                        <p v-else class="text-xs text-faint">赛中不公布名次。</p>
                    </div>
                    <p v-else class="text-sm text-muted">
                        <Link href="/login" class="text-accent hover:underline">登录</Link>
                        后可以查看并提交本场比赛。
                    </p>
                </Card>
            </aside>
        </div>
    </AppLayout>
</template>
