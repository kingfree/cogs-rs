<script setup lang="ts">
import { Form, Link } from '@inertiajs/vue3';
import { ref } from 'vue';
import MarkdownEditor from '../../components/MarkdownEditor.vue';
import AppLayout from '../../layouts/AppLayout.vue';
import Button from '../../components/ui/Button.vue';
import Card from '../../components/ui/Card.vue';
import Field from '../../components/ui/Field.vue';
import Input from '../../components/ui/Input.vue';
import PageHeader from '../../components/ui/PageHeader.vue';

const props = defineProps<{
    page?: { id: number; title: string; body: string; read_force: number; group_id?: number } | null;
}>();

const action = props.page ? `/pages/${props.page.id}` : '/pages';
const title = ref(props.page?.title ?? '');
const readForce = ref(String(props.page?.read_force ?? 0));
const groupId = ref(String(props.page?.group_id ?? 0));
const body = ref(props.page?.body ?? '');
</script>

<template>
    <AppLayout>
        <PageHeader
            :title="page ? '修改页面' : '新建页面'"
            :description="page ? `#${page.id} · ${page.title}` : '创建公告或站点文档，正文支持 Markdown 与公式。'"
            :eyebrow="page ? '编辑' : '新建'"
        >
            <template #actions>
                <Link :href="page ? `/pages/${page.id}` : '/pages'" class="btn btn-ghost">
                    {{ page ? '查看页面' : '返回列表' }}
                </Link>
            </template>
        </PageHeader>

        <Form :action="action" method="post" class="max-w-2xl space-y-4" v-slot="{ errors, processing }">
            <Card title="页面内容">
                <div class="space-y-4">
                    <Field label="标题" :error="errors.title" required>
                        <Input v-model="title" name="title" maxlength="80" required />
                    </Field>
                    <div class="space-y-1.5" role="group" aria-labelledby="page-body-label">
                        <p id="page-body-label" class="field-label">正文（Markdown）</p>
                        <MarkdownEditor v-model="body" name="body" />
                        <p v-if="errors.body" class="field-error" role="alert">{{ errors.body }}</p>
                    </div>
                </div>
            </Card>

            <Card title="访问控制" description="控制谁能阅读这个页面。">
                <div class="grid gap-4 sm:grid-cols-2">
                    <Field
                        label="阅读权限"
                        :error="errors.read_force"
                        hint="用户 read_force 不低于该值才可阅读，0 表示公开。"
                    >
                        <Input v-model="readForce" name="read_force" type="number" min="0" />
                    </Field>
                    <Field label="开放分组 ID" :error="errors.group_id" hint="0 表示不限制；仅对应分组成员可访问。">
                        <Input v-model="groupId" name="group_id" type="number" min="0" />
                    </Field>
                </div>
            </Card>

            <div class="flex flex-wrap items-center gap-2">
                <Button type="submit" variant="primary" :loading="processing">保存页面</Button>
                <Link :href="page ? `/pages/${page.id}` : '/pages'" class="btn btn-secondary">取消</Link>
            </div>
        </Form>
    </AppLayout>
</template>
