<script setup lang="ts">
import { Form, Link } from '@inertiajs/vue3';
import { computed } from 'vue';
import CodeBlock from '../../components/CodeBlock.vue';
import AppLayout from '../../layouts/AppLayout.vue';
import Alert from '../../components/ui/Alert.vue';
import Badge from '../../components/ui/Badge.vue';
import Button from '../../components/ui/Button.vue';
import Card from '../../components/ui/Card.vue';
import DescRow from '../../components/ui/DescRow.vue';
import Icon from '../../components/ui/Icon.vue';
import PageHeader from '../../components/ui/PageHeader.vue';
import ResultLetters from '../../components/ui/ResultLetters.vue';
import { isAccepted, letterGroups, protocolLetters, resultSummary } from '../../lib/result';
import { userLabel } from '../../lib/text';

type Submission = {
    id: number;
    language: number;
    score: number;
    accepted?: number;
    runtime: number;
    memory: number;
    result?: string | null;
    submitted_at?: number;
    problem?: { id: number; name: string };
    user?: { id: number; name: string; username: string };
};

const props = defineProps<{
    submission: Submission;
    source?: string | null;
    sourceMissing: boolean;
    languageName: string;
    canViewCode: boolean;
    canViewUser: boolean;
    canRejudge: boolean;
}>();

const accepted = computed(() => isAccepted(props.submission.result, props.submission.accepted));

const highlightLang = computed(
    () =>
        ({ 0: 'plaintext', 1: 'c', 2: 'cpp', 3: 'plaintext', 4: 'python' } as Record<number, string>)[
            props.submission.language
        ] ?? 'plaintext',
);

const letters = computed(() => protocolLetters(props.submission.result));
const groups = computed(() => letterGroups(props.submission.result));
const detail = computed(() => {
    const lines = (props.submission.result ?? '').split('\n');
    let index = 0;
    while (index < lines.length) {
        const trimmed = lines[index].trim();
        if (!trimmed || /^[AWTMERCDNP]+$/i.test(trimmed)) {
            index += 1;
            continue;
        }
        break;
    }
    return lines.slice(index).join('\n').trim();
});
const summaryText = computed(() => {
    const list = letters.value;
    if (!list.length) return resultSummary(props.submission.result);
    const passed = list.filter((letter) => letter === 'A').length;
    return passed === list.length ? `Accepted ${passed}/${list.length}` : `${passed}/${list.length} passed`;
});
const hasResult = computed(() => {
    const text = (props.submission.result ?? '').trim();
    return text !== '' && text !== 'Pending';
});
const statusLabel = computed(() => {
    if (accepted.value) return '通过';
    return hasResult.value ? summaryText.value : '评测中';
});

function when(ts?: number | null) {
    if (!ts) return '—';
    return new Date(ts * 1000).toLocaleString('zh-CN');
}
</script>

<template>
    <AppLayout>
        <PageHeader
            :title="`提交 #${submission.id}`"
            :description="submission.problem ? `题目：${submission.problem.name}` : '评测记录'"
            :eyebrow="`SID ${submission.id}`"
        >
            <template #meta>
                <div class="mt-2 flex flex-wrap items-center gap-2">
                    <Badge :variant="accepted ? 'success' : 'neutral'" size="sm" dot>
                        {{ statusLabel }}
                    </Badge>
                    <Badge variant="neutral" size="sm">{{ languageName }}</Badge>
                    <span class="tnum text-xs text-muted">得分 {{ submission.score }}</span>
                    <span class="tnum text-xs text-muted">{{ (submission.runtime / 1000).toFixed(3) }} s</span>
                    <span class="tnum text-xs text-muted">{{ (submission.memory / 1024).toFixed(2) }} MB</span>
                </div>
            </template>
            <template #actions>
                <Form
                    v-if="canRejudge"
                    :action="`/submissions/${submission.id}/rejudge`"
                    method="post"
                    v-slot="{ processing }"
                >
                    <Button type="submit" variant="secondary" icon="refresh" :loading="processing">重判</Button>
                </Form>
                <Link v-if="submission.problem" :href="`/problems/${submission.problem.id}`" class="btn btn-secondary">
                    <Icon name="book" :size="15" />
                    查看题目
                </Link>
                <Link href="/submissions" class="btn btn-ghost">返回记录</Link>
            </template>
        </PageHeader>

        <div class="grid gap-6 lg:grid-cols-[minmax(0,1fr)_300px]">
            <div class="space-y-6">
                <Card title="评测结果">
                    <template #actions>
                        <Badge v-if="accepted" variant="success" dot>通过</Badge>
                        <Badge v-else-if="hasResult" variant="neutral">{{ summaryText }}</Badge>
                    </template>
                    <template v-if="hasResult">
                        <ResultLetters v-if="groups.length" :result="submission.result" class="gap-1.5" />
                        <p class="mt-2 text-sm" :class="accepted ? 'text-success' : 'text-muted'">
                            {{ summaryText }}
                        </p>
                        <pre
                            v-if="groups.length && detail"
                            class="mt-3 overflow-x-auto whitespace-pre-wrap break-words rounded-cogs border border-line bg-surface-2 p-4 font-mono text-xs leading-relaxed"
                            >{{ detail }}</pre>
                        <pre
                            v-else-if="!groups.length"
                            class="mt-3 overflow-x-auto whitespace-pre-wrap break-words rounded-cogs border border-line bg-surface-2 p-4 font-mono text-xs leading-relaxed"
                            >{{ submission.result }}</pre>
                    </template>
                    <p v-else class="text-sm text-muted">评测尚未产生结果，稍后刷新本页查看。</p>
                </Card>

                <Card v-if="source !== null && source !== undefined" title="源代码" padding="none">
                    <template #actions>
                        <Badge variant="neutral" size="sm">{{ languageName }}</Badge>
                    </template>
                    <CodeBlock :code="source" :language="highlightLang" />
                </Card>
                <Card v-else title="源代码">
                    <Alert v-if="canViewCode" variant="info" title="源码文件缺失">
                        备份库中的旧提交没有源码文件，新提交会保存在 <code>storage/app/private/source</code>。
                        <span class="mt-1 block">可以联系出题人确认评测内容，或重新提交一份代码。</span>
                    </Alert>
                    <Alert v-else variant="warn" title="没有查看代码权限">
                        通过这道题后即可查看代码，或联系出题人授权。
                    </Alert>
                </Card>
            </div>

            <aside class="space-y-4">
                <Card title="提交信息">
                    <dl class="space-y-2.5 text-sm">
                        <DescRow
                            label="题目"
                            align="start"
                            dt-class="shrink-0 text-muted"
                            dd-class="min-w-0 text-right"
                        >
                            <Link
                                v-if="submission.problem"
                                :href="`/problems/${submission.problem.id}`"
                                class="text-accent hover:underline"
                            >
                                {{ submission.problem.name }}
                            </Link>
                            <span v-else class="text-faint">—</span>
                        </DescRow>
                        <DescRow
                            label="用户"
                            align="start"
                            dt-class="shrink-0 text-muted"
                            dd-class="min-w-0 truncate text-right"
                        >
                            <Link
                                v-if="submission.user && canViewUser"
                                :href="`/users/${submission.user.id}`"
                                class="text-accent hover:underline"
                            >
                                {{ userLabel(submission.user) }}
                            </Link>
                            <span v-else-if="submission.user">{{ userLabel(submission.user) }}</span>
                            <span v-else class="text-faint">—</span>
                        </DescRow>
                        <DescRow label="语言" align="start" dt-class="shrink-0 text-muted" dd-class="text-right">{{
                            languageName
                        }}</DescRow>
                        <DescRow
                            label="得分"
                            align="start"
                            dt-class="shrink-0 text-muted"
                            :dd-class="accepted ? 'tnum text-right text-success' : 'tnum text-right'"
                        >
                            {{ submission.score }}
                        </DescRow>
                        <DescRow label="用时" align="start" dt-class="shrink-0 text-muted" dd-class="tnum text-right">
                            {{ (submission.runtime / 1000).toFixed(3) }} s
                        </DescRow>
                        <DescRow label="内存" align="start" dt-class="shrink-0 text-muted" dd-class="tnum text-right">
                            {{ (submission.memory / 1024).toFixed(2) }} MB
                        </DescRow>
                        <DescRow
                            label="提交时间"
                            align="start"
                            dt-class="shrink-0 text-muted"
                            dd-class="tnum text-right"
                        >
                            {{ when(submission.submitted_at) }}
                        </DescRow>
                    </dl>
                </Card>

                <p class="text-sm">
                    <Link href="/submissions" class="text-accent hover:underline">返回评测记录</Link>
                </p>
            </aside>
        </div>
    </AppLayout>
</template>
