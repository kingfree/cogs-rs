<script setup lang="ts">
import { Form, Link } from '@inertiajs/vue3';
import { ref } from 'vue';
import AppLayout from '../../layouts/AppLayout.vue';
import Badge from '../../components/ui/Badge.vue';
import Button from '../../components/ui/Button.vue';
import Card from '../../components/ui/Card.vue';
import DataTable from '../../components/ui/DataTable.vue';
import Field from '../../components/ui/Field.vue';
import Input from '../../components/ui/Input.vue';
import PageHeader from '../../components/ui/PageHeader.vue';
import Tabs from '../../components/ui/Tabs.vue';
import Textarea from '../../components/ui/Textarea.vue';

type UserRef = { username: string; name: string };
type MailRow = {
    id: number;
    title: string;
    read?: boolean;
    sent_at?: number | null;
    from?: UserRef | null;
    to?: UserRef | null;
};

const props = defineProps<{
    inbox: MailRow[];
    sent: MailRow[];
}>();

const unread = props.inbox.filter((mail) => !mail.read).length;

const tab = ref('inbox');
const tabs = [
    { id: 'inbox', label: '收件箱', count: props.inbox.length },
    { id: 'sent', label: '已发送', count: props.sent.length },
];

const inboxColumns = [
    { key: 'title', label: '标题' },
    { key: 'from', label: '发件人', width: '200px' },
    { key: 'sent_at', label: '时间', align: 'right' as const, width: '176px' },
];

const sentColumns = [
    { key: 'title', label: '标题' },
    { key: 'to', label: '收件人', width: '200px' },
    { key: 'sent_at', label: '时间', align: 'right' as const, width: '176px' },
];

function sentAt(value?: number | null) {
    if (!value) return '—';
    return new Date(value * 1000).toLocaleString();
}

function displayName(user?: UserRef | null) {
    if (!user) return '未知用户';
    return user.name || user.username;
}
</script>

<template>
    <AppLayout>
        <PageHeader
            title="信件"
            eyebrow="Mail"
            :description="unread ? '收件箱里有 ' + unread + ' 封未读信件。' : '站内信用于私下沟通，不对外公开。'"
        >
            <template #meta>
                <div class="mt-2 flex flex-wrap items-center gap-2 text-xs text-muted">
                    <Badge variant="neutral">收件 {{ inbox.length }} 封</Badge>
                    <Badge variant="neutral">已发送 {{ sent.length }} 封</Badge>
                    <Badge v-if="unread" variant="accent" dot>{{ unread }} 封未读</Badge>
                </div>
            </template>
            <template #actions>
                <a href="#compose" class="btn btn-secondary">写新信件</a>
            </template>
        </PageHeader>

        <div class="space-y-6">
            <Tabs v-model="tab" :tabs="tabs" aria-label="信件分类">
                <template #panel-inbox>
                    <DataTable
                        :columns="inboxColumns"
                        :rows="inbox"
                        row-key="id"
                        empty-title="收件箱是空的"
                        empty-description="还没有人给你写信。你也可以先用下方的表单给其他用户写一封。"
                        caption="收件箱"
                    >
                        <template #cell-title="{ row }">
                            <div class="flex min-w-0 flex-wrap items-center gap-2">
                                <Link
                                    :href="'/mail/' + row.id"
                                    :class="
                                        row.read
                                            ? 'text-ink hover:text-accent'
                                            : 'font-semibold text-ink hover:text-accent'
                                    "
                                >
                                    {{ row.title }}
                                </Link>
                                <Badge v-if="!row.read" variant="accent">未读</Badge>
                            </div>
                        </template>
                        <template #cell-from="{ row }">
                            <span class="text-sm">{{ displayName(row.from) }}</span>
                            <span v-if="row.from" class="text-xs text-faint">@{{ row.from.username }}</span>
                        </template>
                        <template #cell-sent_at="{ row }">
                            <span class="tnum text-xs text-muted">{{ sentAt(row.sent_at) }}</span>
                        </template>
                    </DataTable>
                </template>

                <template #panel-sent>
                    <DataTable
                        :columns="sentColumns"
                        :rows="sent"
                        row-key="id"
                        empty-title="还没有发出过信件"
                        empty-description="写出的信件会保留在这里，方便回看与追问。"
                        caption="已发送信件"
                    >
                        <template #cell-title="{ row }">
                            <Link :href="'/mail/' + row.id" class="text-ink hover:text-accent">{{ row.title }}</Link>
                        </template>
                        <template #cell-to="{ row }">
                            <span class="text-sm">{{ displayName(row.to) }}</span>
                            <span v-if="row.to" class="text-xs text-faint">@{{ row.to.username }}</span>
                        </template>
                        <template #cell-sent_at="{ row }">
                            <span class="tnum text-xs text-muted">{{ sentAt(row.sent_at) }}</span>
                        </template>
                    </DataTable>
                </template>
            </Tabs>

            <div id="compose" class="max-w-2xl scroll-mt-24">
                <Form action="/mail" method="post" class="space-y-4" v-slot="{ errors, processing }">
                    <Card title="写新信件" description="收件人用登录用户名（usr）指定，填写错误会提示不存在。">
                        <div class="space-y-4">
                            <Field label="收件人用户名" required :error="errors.to" hint="对方的登录用户名，不是昵称。">
                                <Input name="to" autocomplete="off" required placeholder="username" />
                            </Field>
                            <Field label="标题" required :error="errors.title">
                                <Input name="title" required :maxlength="120" placeholder="一句话说明来信目的" />
                            </Field>
                            <Field label="正文" required :error="errors.body">
                                <Textarea name="body" :rows="6" required placeholder="写下你想说的话…" />
                            </Field>
                        </div>
                        <template #footer>
                            <Button type="submit" variant="primary" :loading="processing">发送</Button>
                        </template>
                    </Card>
                </Form>
            </div>
        </div>
    </AppLayout>
</template>
