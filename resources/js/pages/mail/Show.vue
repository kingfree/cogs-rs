<script setup lang="ts">
import { Link } from '@inertiajs/vue3';
import AppLayout from '../../layouts/AppLayout.vue';
import MarkdownView from '../../components/MarkdownView.vue';
import Card from '../../components/ui/Card.vue';
import DescRow from '../../components/ui/DescRow.vue';
import PageHeader from '../../components/ui/PageHeader.vue';

type UserRef = { name: string; username: string };

const props = defineProps<{
    mail: {
        id?: number;
        title: string;
        body?: string | null;
        read?: boolean;
        sent_at?: number | null;
        from?: UserRef | null;
        to?: UserRef | null;
    };
}>();

function displayName(user?: UserRef | null) {
    if (!user) return '未知用户';
    return user.name || user.username;
}

const sender = displayName(props.mail.from);
const recipient = displayName(props.mail.to);
const sentAt = props.mail.sent_at ? new Date(props.mail.sent_at * 1000).toLocaleString() : '';
</script>

<template>
    <AppLayout>
        <PageHeader :title="mail.title" eyebrow="Mail" :description="'由 ' + sender + ' 发给 ' + recipient">
            <template #meta>
                <div class="mt-2 flex flex-wrap items-center gap-2 text-xs text-muted">
                    <span>发件人 {{ sender }}</span>
                    <span aria-hidden="true">·</span>
                    <span>收件人 {{ recipient }}</span>
                    <template v-if="sentAt">
                        <span aria-hidden="true">·</span>
                        <span class="tnum">{{ sentAt }}</span>
                    </template>
                </div>
            </template>
            <template #actions>
                <Link href="/mail" class="btn btn-secondary">返回信件</Link>
            </template>
        </PageHeader>

        <div class="grid gap-6 lg:grid-cols-[minmax(0,1fr)_280px]">
            <Card title="信件正文">
                <MarkdownView :source="mail.body || ''" />
            </Card>

            <aside class="space-y-4">
                <Card title="信件信息" padding="sm">
                    <dl class="space-y-2 text-sm">
                        <DescRow
                            label="发件人"
                            align="start"
                            dt-class="flex-none text-muted"
                            dd-class="min-w-0 text-right"
                        >
                            <span class="block truncate">{{ sender }}</span>
                            <span v-if="mail.from" class="block truncate text-xs text-faint"
                                >@{{ mail.from.username }}</span
                            >
                        </DescRow>
                        <DescRow
                            label="收件人"
                            align="start"
                            dt-class="flex-none text-muted"
                            dd-class="min-w-0 text-right"
                        >
                            <span class="block truncate">{{ recipient }}</span>
                            <span v-if="mail.to" class="block truncate text-xs text-faint"
                                >@{{ mail.to.username }}</span
                            >
                        </DescRow>
                        <DescRow v-if="sentAt" label="时间" dd-class="tnum text-right text-xs">{{ sentAt }}</DescRow>
                    </dl>
                </Card>

                <Card title="回信" padding="sm">
                    <p class="text-sm text-muted">
                        回信需要重新填写收件人与标题：
                        <Link href="/mail" class="text-accent hover:underline">去写信</Link>
                    </p>
                </Card>
            </aside>
        </div>
    </AppLayout>
</template>
