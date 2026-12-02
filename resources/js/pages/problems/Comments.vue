<script setup lang="ts">
import { Link, router } from '@inertiajs/vue3';
import { ref } from 'vue';
import AppLayout from '../../layouts/AppLayout.vue';
import Button from '../../components/ui/Button.vue';
import Card from '../../components/ui/Card.vue';
import EmptyState from '../../components/ui/EmptyState.vue';
import Field from '../../components/ui/Field.vue';
import Input from '../../components/ui/Input.vue';
import MarkdownView from '../../components/MarkdownView.vue';
import PageHeader from '../../components/ui/PageHeader.vue';
import Pagination from '../../components/ui/Pagination.vue';

type CommentRow = {
    id: number;
    problem_id: number;
    detail?: string | null;
    posted_at: number;
    user?: { id: number; name: string; username: string };
    problem?: { id: number; name: string };
};

const props = defineProps<{
    comments: {
        data: CommentRow[];
        links: { url: string | null; label: string; active: boolean }[];
        total?: number;
        from?: number | null;
        to?: number | null;
    };
    filters: { pid?: number | null; uid?: number | null; key?: string | null };
}>();

const pid = ref(props.filters.pid == null ? '' : String(props.filters.pid));
const uid = ref(props.filters.uid == null ? '' : String(props.filters.uid));
const keyword = ref(props.filters.key ?? '');

function userLabel(user?: { name: string; username: string } | null) {
    return user?.name || user?.username || '已注销用户';
}

function when(ts: number) {
    if (!ts) return '—';
    return new Date(ts * 1000).toLocaleString('zh-CN', {
        year: 'numeric',
        month: '2-digit',
        day: '2-digit',
        hour: '2-digit',
        minute: '2-digit',
    });
}

function search() {
    const params: Record<string, string> = {};
    if (pid.value.trim()) params.pid = pid.value.trim();
    if (uid.value.trim()) params.uid = uid.value.trim();
    if (keyword.value.trim()) params.key = keyword.value.trim();
    router.get('/comments', params, { preserveScroll: true, preserveState: true });
}
</script>

<template>
    <AppLayout>
        <PageHeader title="评论" description="检索全站题目讨论，按发布时间倒序排列。" eyebrow="讨论">
            <template #meta>
                <p v-if="comments.total !== undefined" class="tnum mt-1 text-xs text-muted">
                    共 {{ comments.total }} 条评论
                    <template v-if="comments.from && comments.to">· 当前 {{ comments.from }}–{{ comments.to }}</template>
                </p>
            </template>
        </PageHeader>

        <form class="mb-4 flex flex-wrap items-end gap-2 sm:gap-3" role="search" aria-label="筛选评论" @submit.prevent="search()">
            <Field label="题目 PID" class="min-w-0 w-full sm:w-32">
                <Input v-model="pid" name="pid" inputmode="numeric" placeholder="PID" />
            </Field>
            <Field label="用户 UID" class="min-w-0 w-full sm:w-32">
                <Input v-model="uid" name="uid" inputmode="numeric" placeholder="UID" />
            </Field>
            <Field label="关键词" class="min-w-0 w-full sm:w-64">
                <Input v-model="keyword" name="key" type="search" placeholder="搜索评论内容" />
            </Field>
            <Button type="submit" variant="secondary" icon="filter" class="self-end">检索</Button>
        </form>

        <Card padding="none">
            <div v-if="comments.data.length" class="divide-y divide-line">
                <article v-for="comment in comments.data" :key="comment.id" class="p-4 sm:p-5">
                    <div class="flex flex-wrap items-center gap-x-2 gap-y-1 text-xs text-muted">
                        <Link
                            v-if="comment.user"
                            :href="`/users/${comment.user.id}`"
                            class="text-accent hover:underline"
                        >
                            {{ userLabel(comment.user) }}
                        </Link>
                        <span v-else>已注销用户</span>
                        <span aria-hidden="true">·</span>
                        <Link :href="`/problems/${comment.problem_id}`" class="hover:underline">
                            P{{ comment.problem_id }} {{ comment.problem?.name ?? '' }}
                        </Link>
                        <span aria-hidden="true">·</span>
                        <span class="tnum text-faint">{{ when(comment.posted_at) }}</span>
                    </div>
                    <MarkdownView :source="comment.detail || ''" class="mt-2" />
                </article>
            </div>
            <EmptyState
                v-else
                title="没有匹配的评论"
                description="调整 PID、UID 或关键词后再试。"
            />
        </Card>

        <Pagination v-if="comments.links.length > 3" class="mt-4" :links="comments.links" aria-label="评论分页" />
    </AppLayout>
</template>
