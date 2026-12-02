<script setup lang="ts">
import { Form, Link, usePage } from '@inertiajs/vue3';
import { computed, ref } from 'vue';
import AppLayout from '../../layouts/AppLayout.vue';
import Alert from '../../components/ui/Alert.vue';
import Badge from '../../components/ui/Badge.vue';
import Button from '../../components/ui/Button.vue';
import Card from '../../components/ui/Card.vue';
import CodeEditor from '../../components/CodeEditor.vue';
import EmptyState from '../../components/ui/EmptyState.vue';
import Field from '../../components/ui/Field.vue';
import Icon from '../../components/ui/Icon.vue';
import Input from '../../components/ui/Input.vue';
import MarkdownView from '../../components/MarkdownView.vue';
import PageHeader from '../../components/ui/PageHeader.vue';
import Select from '../../components/ui/Select.vue';
import Textarea from '../../components/ui/Textarea.vue';

type Problem = {
    id: number;
    name: string;
    filename: string;
    detail?: string | null;
    time_limit: number;
    memory_limit?: number | null;
    plugin: number;
    submittable: boolean;
    accept_count: number;
    submit_count: number;
    data_count: number;
};
type CommentItem = {
    id: number;
    detail?: string | null;
    show_code: boolean;
    posted_at?: number;
    user?: { id: number; name: string; username: string };
};
type TagItem = { id: number; category?: { id: number; name: string } | null };
type RankItem = {
    id: number;
    score: number;
    user?: { id: number; name: string; username: string };
};
type MineItem = { id: number; score: number; result?: string | null };

const props = defineProps<{
    problem: Problem;
    comments: CommentItem[];
    tags: TagItem[];
    ranks: RankItem[];
    mine?: MineItem | null;
    pluginName: string;
    difficultyName: string;
    canSubmit: boolean;
    canEdit: boolean;
    canData: boolean;
    canTag: boolean;
}>();

const page = usePage();
const signedIn = computed(() => Boolean(page.props.auth));

const language = ref("2");
const source = ref("");
const showCode = ref(false);

const languageOptions = [
    { label: 'C++', value: '2' },
    { label: 'C', value: '1' },
    { label: 'Pascal', value: '0' },
    { label: 'Python', value: '4' },
];

const editorLanguage = computed(
    () =>
        ({ 0: 'pascal', 1: 'c', 2: 'cpp', 4: 'python' } as Record<string, string>)[language.value] ??
        'plaintext',
);

const rate = computed(() => {
    if (!props.problem.submit_count) return "0%";
    return `${((props.problem.accept_count / props.problem.submit_count) * 100).toFixed(2)}%`;
});

function userLabel(user?: { name: string; username: string } | null) {
    return user?.name || user?.username || '已注销用户';
}

function when(ts?: number | null) {
    if (!ts) return '';
    return new Date(ts * 1000).toLocaleString('zh-CN', {
        month: '2-digit',
        day: '2-digit',
        hour: '2-digit',
        minute: '2-digit',
    });
}
</script>

<template>
    <AppLayout>
        <PageHeader
            :title="problem.name"
            description="文件输入输出评测，请使用题目指定的文件名读写。"
            :eyebrow="`P${problem.id}`"
        >
            <template #meta>
                <div class="mt-2 flex flex-wrap items-center gap-2">
                    <Badge variant="accent" size="sm">{{ difficultyName }}</Badge>
                    <Badge variant="neutral" size="sm">{{ pluginName }}</Badge>
                    <Badge v-if="!problem.submittable" variant="warn" size="sm">待审核</Badge>
                    <span class="tnum text-xs text-muted">时限 {{ problem.time_limit }} ms</span>
                    <span class="tnum text-xs text-muted">内存 {{ problem.memory_limit ?? 128 }} MB</span>
                    <span class="break-all text-xs text-muted">{{ problem.filename }}.in / {{ problem.filename }}.out</span>
                </div>
                <div v-if="tags.length" class="mt-2 flex flex-wrap gap-1.5">
                    <Link
                        v-for="tag in tags"
                        :key="tag.id"
                        :href="`/problems?caid=${tag.category?.id}`"
                        class="inline-flex"
                    >
                        <Badge variant="outline" size="sm">{{ tag.category?.name }}</Badge>
                    </Link>
                </div>
            </template>
            <template #actions>
                <Link v-if="canSubmit" href="#submit" class="btn btn-primary">
                    <Icon name="terminal" :size="15" />
                    提交代码
                </Link>
                <Link v-if="canEdit" :href="`/problems/${problem.id}/edit`" class="btn btn-secondary">
                    <Icon name="settings" :size="15" />
                    修改该题
                </Link>
                <Link v-if="canData" :href="`/problems/${problem.id}/testdata`" class="btn btn-secondary">
                    <Icon name="database" :size="15" />
                    测试数据
                </Link>
                <Link :href="`/submissions?pid=${problem.id}`" class="btn btn-ghost">提交状态</Link>
            </template>
        </PageHeader>

        <div class="grid gap-6 lg:grid-cols-[minmax(0,1fr)_300px]">
            <div class="space-y-6">
                <Card title="题目描述">
                    <MarkdownView v-if="problem.detail" :source="problem.detail" />
                    <p v-else class="text-sm text-muted">这道题还没有详细描述，可以先联系出题人补充题面。</p>
                </Card>

                <Card v-if="canSubmit" id="submit" title="提交代码" description="评测使用文件输入输出，请勿读写标准输入输出。">
                    <Form
                        :action="`/problems/${problem.id}/submissions`"
                        method="post"
                        class="space-y-4"
                        v-slot="{ errors, processing }"
                    >
                        <Field label="语言" :error="errors.language" class="sm:max-w-xs">
                            <Select v-model="language" name="language" :options="languageOptions" />
                        </Field>
                        <Field
                            label="源代码"
                            :error="errors.source"
                            hint="提交后可在记录页查看评测结果与源码。"
                        >
                            <CodeEditor
                                v-model="source"
                                name="source"
                                :language="editorLanguage"
                                height="420px"
                                placeholder="请使用文件输入输出，不要使用 stdin/stdout。"
                            />
                        </Field>
                        <Button type="submit" variant="primary" icon="terminal" :loading="processing">
                            提交评测
                        </Button>
                    </Form>
                </Card>
                <Alert v-else variant="info" title="暂不可提交">
                    {{ signedIn ? '这道题尚未开放提交，审核通过后即可提交评测。' : '登录后可提交代码并参与评论。题目使用文件输入输出。' }}
                </Alert>

                <Card title="评论" :description="`${comments.length} 条讨论，按时间倒序`">
                    <div v-if="comments.length" class="divide-y divide-line">
                        <article v-for="comment in comments" :key="comment.id" class="py-4 first:pt-0 last:pb-0">
                            <div class="flex flex-wrap items-center gap-2 text-xs text-muted">
                                <Link
                                    v-if="comment.user"
                                    :href="`/users/${comment.user.id}`"
                                    class="text-accent hover:underline"
                                >
                                    {{ userLabel(comment.user) }}
                                </Link>
                                <span v-else>已注销用户</span>
                                <span v-if="comment.posted_at" class="tnum text-faint">{{ when(comment.posted_at) }}</span>
                                <Badge v-if="comment.show_code" variant="info" size="sm">附代码链接</Badge>
                            </div>
                            <MarkdownView :source="comment.detail || ''" class="mt-2" />
                        </article>
                    </div>
                    <EmptyState
                        v-else
                        compact
                        title="还没有评论"
                        description="成为第一个分享思路的人。"
                    />

                    <Form
                        v-if="signedIn"
                        :action="`/problems/${problem.id}/comments`"
                        method="post"
                        class="mt-4 space-y-3 border-t border-line pt-4"
                        v-slot="{ errors, processing }"
                    >
                        <Field label="评论内容" :error="errors.detail">
                            <Textarea
                                name="detail"
                                :rows="4"
                                placeholder="分享思路、坑点或题目问题（支持 Markdown 与 $…$ 公式）。"
                                required
                            />
                        </Field>
                        <label for="show-code" class="flex items-center gap-2 text-sm text-muted">
                            <input id="show-code" v-model="showCode" type="checkbox" name="show_code" value="1" />
                            允许他人查看我的最近提交代码
                        </label>
                        <Button type="submit" variant="secondary" :loading="processing">发表评论</Button>
                    </Form>
                    <p v-else class="mt-4 border-t border-line pt-4 text-sm text-muted">
                        <Link href="/login" class="text-accent hover:underline">登录</Link> 后可以参与讨论。
                    </p>
                </Card>
            </div>

            <aside class="space-y-4">
                <Card title="统计">
                    <dl class="space-y-2 text-sm">
                        <div class="flex items-center justify-between gap-2">
                            <dt class="text-muted">通过</dt>
                            <dd class="tnum">{{ problem.accept_count }}</dd>
                        </div>
                        <div class="flex items-center justify-between gap-2">
                            <dt class="text-muted">提交</dt>
                            <dd class="tnum">{{ problem.submit_count }}</dd>
                        </div>
                        <div class="flex items-center justify-between gap-2">
                            <dt class="text-muted">通过率</dt>
                            <dd class="tnum">{{ rate }}</dd>
                        </div>
                        <div class="flex items-center justify-between gap-2">
                            <dt class="text-muted">测试点</dt>
                            <dd class="tnum">{{ problem.data_count }}</dd>
                        </div>
                        <div class="flex items-center justify-between gap-2">
                            <dt class="text-muted">时限</dt>
                            <dd class="tnum">{{ problem.time_limit }} ms</dd>
                        </div>
                        <div class="flex items-center justify-between gap-2">
                            <dt class="text-muted">内存</dt>
                            <dd class="tnum">{{ problem.memory_limit ?? 128 }} MB</dd>
                        </div>
                    </dl>
                </Card>

                <Card v-if="mine" title="我的最好成绩">
                    <div class="flex flex-wrap items-baseline justify-between gap-2">
                        <div class="flex items-baseline gap-1">
                            <Link :href="`/submissions/${mine.id}`" class="tnum text-2xl font-semibold text-accent">
                                {{ mine.score }}
                            </Link>
                            <span class="text-xs text-muted">分</span>
                        </div>
                        <Link :href="`/submissions/${mine.id}`" class="text-xs text-accent hover:underline">查看详情</Link>
                    </div>
                </Card>

                <Card title="本题排名" description="按得分排序的前 12 条提交">
                    <ol v-if="ranks.length" class="space-y-2 text-sm">
                        <li v-for="(row, index) in ranks" :key="row.id" class="flex items-baseline justify-between gap-2">
                            <span class="flex min-w-0 items-baseline gap-2">
                                <span class="tnum w-5 shrink-0 text-xs text-faint">{{ index + 1 }}</span>
                                <Link
                                    v-if="row.user"
                                    :href="`/users/${row.user.id}`"
                                    class="truncate hover:underline"
                                >
                                    {{ userLabel(row.user) }}
                                </Link>
                                <span v-else class="truncate text-faint">已注销用户</span>
                            </span>
                            <span class="tnum shrink-0 text-xs text-muted">{{ row.score }}</span>
                        </li>
                    </ol>
                    <EmptyState v-else compact title="还没有提交" description="第一个提交的人会出现在这里。" />
                </Card>

                <Card title="分类">
                    <div v-if="tags.length" class="flex flex-wrap gap-1.5">
                        <Link
                            v-for="tag in tags"
                            :key="tag.id"
                            :href="`/problems?caid=${tag.category?.id}`"
                            class="inline-flex"
                        >
                            <Badge variant="accent" size="sm">{{ tag.category?.name }}</Badge>
                        </Link>
                    </div>
                    <p v-else class="text-sm text-muted">还没有分类标签。</p>
                    <Form
                        v-if="canTag"
                        :action="`/problems/${problem.id}/tags`"
                        method="post"
                        class="mt-4 space-y-2 border-t border-line pt-4"
                        v-slot="{ errors, processing }"
                    >
                        <Field label="添加分类" :error="errors.name" hint="最多 24 个字符，不存在时会自动创建。">
                            <Input name="name" maxlength="24" placeholder="例如：图论" required />
                        </Field>
                        <Button type="submit" variant="secondary" size="sm" :loading="processing">添加分类</Button>
                    </Form>
                </Card>

                <p class="text-sm">
                    <Link href="/problems" class="text-accent hover:underline">返回题库</Link>
                </p>
            </aside>
        </div>
    </AppLayout>
</template>
