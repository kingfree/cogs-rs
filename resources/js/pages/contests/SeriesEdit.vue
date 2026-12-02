<script setup lang="ts">
import { Form, Link } from '@inertiajs/vue3';
import AppLayout from '../../layouts/AppLayout.vue';
import Button from '../../components/ui/Button.vue';
import Card from '../../components/ui/Card.vue';
import Field from '../../components/ui/Field.vue';
import Input from '../../components/ui/Input.vue';
import PageHeader from '../../components/ui/PageHeader.vue';

const props = defineProps<{
    series?: { id: number; name: string; contains?: string | null } | null;
}>();

const action = props.series ? '/contests/series/' + props.series.id : '/contests/series';

const title = props.series ? '修改比赛系列' : '添加比赛系列';
const description = '系列决定一场比赛包含哪些题目；场次决定时间与成绩公布。';
</script>

<template>
    <AppLayout>
        <PageHeader :title="title" eyebrow="Contests" :description="description">
            <template #actions>
                <Link href="/contests" class="btn btn-ghost">返回比赛</Link>
            </template>
        </PageHeader>

        <Form :action="action" method="post" class="max-w-2xl space-y-4" v-slot="{ errors, processing }">
            <Card title="系列信息">
                <div class="space-y-4">
                    <Field label="系列名称" required :error="errors.name" hint="显示在比赛列表和比赛页标题上。">
                        <Input name="name" :model-value="series?.name ?? ''" required autocomplete="off" />
                    </Field>
                    <Field
                        label="题目 PID 列表"
                        :error="errors.contains"
                        hint="用逗号或空格分隔，例如 1001,1002,1003；比赛页按 PID 升序展示。"
                    >
                        <Input name="contains" :model-value="series?.contains ?? ''" placeholder="1001,1002,1003" />
                    </Field>
                </div>
                <template #footer>
                    <Link href="/contests" class="btn btn-secondary">取消</Link>
                    <Button type="submit" variant="primary" :loading="processing">保存</Button>
                </template>
            </Card>
        </Form>
    </AppLayout>
</template>
