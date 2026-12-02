<script setup lang="ts">
import { Form, Link } from '@inertiajs/vue3';
import { computed } from 'vue';
import AppLayout from '../../layouts/AppLayout.vue';
import Alert from '../../components/ui/Alert.vue';
import Button from '../../components/ui/Button.vue';
import Card from '../../components/ui/Card.vue';
import EmptyState from '../../components/ui/EmptyState.vue';
import Field from '../../components/ui/Field.vue';
import Input from '../../components/ui/Input.vue';
import MarkdownView from '../../components/MarkdownView.vue';
import PageHeader from '../../components/ui/PageHeader.vue';
import Textarea from '../../components/ui/Textarea.vue';

type CommentItem = {
    id: number;
    detail?: string | null;
    parent_id: number;
    posted_at?: number;
    user?: { id: number; name: string; username: string };
};

const props = defineProps<{
    page: { id: number; title: string; body: string };
    comments?: CommentItem[];
    canComment?: boolean;
}>();

const items = computed(() => props.comments ?? []);
const commentCount = computed(() => items.value.length);

function userLabel(user?: { name: string; username: string } | null) {
    return user?.name || user?.username || '已注销用户';
}

function when(ts?: number | null) {
    if (!ts) return '';
    return new Date(ts * 1000).toLocaleString('zh-CN', {
        year: 'numeric',
        month: '2-digit',
        day: '2-digit',
        hour: '2-digit',
        minute: '2-digit',
    });
}
</script>

<template>
    <AppLayout>
        <PageHeader :title="page.title" :eyebrow="`页面 · #${page.id}`">
            <template #actions>
                <Link href="/pages" class="btn btn-ghost">返回页面列表</Link>
            </template>
        </PageHeader>

        <div class="grid gap-6 lg:grid-cols-[minmax(0,1fr)_300px]">
            <div class="space-y-6">
                <Card>
                    <MarkdownView :source="page.body" />
                </Card>

                <Card title="回复" :description="`${commentCount} 条回复`">
                    <div v-if="items.length" class="divide-y divide-line">
                        <div
                            v-for="comment in items"
                            :key="comment.id"
                            class="py-4 first:pt-0 last:pb-0"
                            :class="comment.parent_id ? 'pl-6' : ''"
                        >
                            <div class="flex flex-wrap items-center gap-x-2 gap-y-1 text-xs text-muted">
                                <Link
                                    v-if="comment.user"
                                    :href="`/users/${comment.user.id}`"
                                    class="text-accent hover:underline"
                                >
                                    {{ userLabel(comment.user) }}
                                </Link>
                                <span v-else>已注销用户</span>
                                <span v-if="comment.parent_id" class="rounded-cogs border border-line px-1.5 text-[11px]">回复</span>
                                <span v-if="comment.posted_at" class="tnum text-faint">{{ when(comment.posted_at) }}</span>
                            </div>
                            <MarkdownView :source="comment.detail || ''" class="mt-2" />

                            <Form
                                v-if="canComment"
                                :action="`/pages/${page.id}/comments`"
                                method="post"
                                class="mt-2 flex flex-wrap items-center gap-2"
                            >
                                <input type="hidden" name="parent_id" :value="comment.id" />
                                <div class="min-w-[12rem] flex-1">
                                    <Input name="detail" aria-label="回复内容" placeholder="回复这条评论" required />
                                </div>
                                <Button type="submit" variant="secondary" size="sm">回复</Button>
                            </Form>
                        </div>
                    </div>
                    <EmptyState v-else compact title="还没有回复" description="登录后可以在这里参与讨论。" />

                    <Form
                        v-if="canComment"
                        :action="`/pages/${page.id}/comments`"
                        method="post"
                        class="mt-4 space-y-3 border-t border-line pt-4"
                        v-slot="{ errors, processing }"
                    >
                        <input type="hidden" name="parent_id" value="0" />
                        <Field label="回复内容" :error="errors.detail">
                            <Textarea name="detail" :rows="4" placeholder="写下你的回复（支持 Markdown 与 $…$ 公式）。" required />
                        </Field>
                        <Button type="submit" variant="primary" :loading="processing">发表回复</Button>
                    </Form>
                    <Alert v-else variant="info" title="登录后可回复" class="mt-4">
                        使用 COGS 账号登录后即可参与页面讨论。
                    </Alert>
                </Card>
            </div>

            <aside class="space-y-4">
                <Card title="页面信息">
                    <dl class="space-y-2 text-sm">
                        <div class="flex items-center justify-between gap-2">
                            <dt class="text-muted">编号</dt>
                            <dd class="tnum">#{{ page.id }}</dd>
                        </div>
                        <div class="flex items-center justify-between gap-2">
                            <dt class="text-muted">回复</dt>
                            <dd class="tnum">{{ commentCount }}</dd>
                        </div>
                    </dl>
                </Card>
                <Card title="快捷入口">
                    <ul class="space-y-2 text-sm">
                        <li><Link href="/pages" class="text-accent hover:underline">全部页面</Link></li>
                        <li><Link href="/help" class="text-accent hover:underline">帮助中心</Link></li>
                        <li><Link href="/problems" class="text-accent hover:underline">题目列表</Link></li>
                    </ul>
                </Card>
            </aside>
        </div>
    </AppLayout>
</template>
