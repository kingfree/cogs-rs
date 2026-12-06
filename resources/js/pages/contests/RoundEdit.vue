<script setup lang="ts">
import { Form, Link } from '@inertiajs/vue3';
import { ref } from 'vue';
import AppLayout from '../../layouts/AppLayout.vue';
import Button from '../../components/ui/Button.vue';
import Card from '../../components/ui/Card.vue';
import Field from '../../components/ui/Field.vue';
import MarkdownEditor from '../../components/MarkdownEditor.vue';
import Input from '../../components/ui/Input.vue';
import PageHeader from '../../components/ui/PageHeader.vue';
import Select from '../../components/ui/Select.vue';

const props = defineProps<{
    round?: {
        id: number;
        series_id: number;
        intro?: string | null;
        start_time: number;
        end_time: number;
        show_score: number;
        read_force: number;
        group_id: number;
    } | null;
    series: { id: number; name: string }[];
}>();

const action = props.round ? '/contests/' + props.round.id : '/contests/rounds';
const title = props.round ? '修改场次' : '添加场次';
const description = '时间是 Unix 秒级时间戳；比赛开始前普通用户访问详情页会得到 403。';

const seriesOptions = props.series.map((item) => ({ label: item.name, value: String(item.id) }));

const showScoreOptions = [
    { label: '赛后公布成绩', value: '1' },
    { label: '不公布成绩', value: '0' },
];

const start = ref(String(props.round?.start_time ?? 0));
const end = ref(String(props.round?.end_time ?? 0));
const intro = ref(props.round?.intro ?? '');

function preview(value: string) {
    const seconds = Number(value);
    if (!seconds || Number.isNaN(seconds)) return '未设置';
    return new Date(seconds * 1000).toLocaleString();
}
</script>

<template>
    <AppLayout>
        <PageHeader :title="title" eyebrow="Contests" :description="description">
            <template #actions>
                <Link v-if="round" :href="'/contests/' + round.id" class="btn btn-secondary">查看比赛</Link>
                <Link href="/contests" class="btn btn-ghost">返回比赛</Link>
            </template>
        </PageHeader>

        <Form :action="action" method="post" class="max-w-2xl space-y-4" v-slot="{ errors, processing }">
            <Card title="场次信息">
                <div class="space-y-4">
                    <Field
                        label="所属系列"
                        required
                        :error="errors.series_id"
                        hint="系列里的 PID 列表决定本场比赛的题目。"
                    >
                        <Select
                            name="series_id"
                            :model-value="round ? String(round.series_id) : ''"
                            :options="seriesOptions"
                            placeholder="选择系列"
                            required
                        />
                    </Field>

                    <div class="grid gap-4 sm:grid-cols-2">
                        <Field
                            label="开始时间（Unix 秒）"
                            :error="errors.start_time"
                            :hint="'解析为：' + preview(start)"
                        >
                            <Input v-model="start" name="start_time" type="number" min="0" />
                        </Field>
                        <Field label="结束时间（Unix 秒）" :error="errors.end_time" :hint="'解析为：' + preview(end)">
                            <Input v-model="end" name="end_time" type="number" min="0" />
                        </Field>
                    </div>

                    <Field
                        label="成绩公布"
                        :error="errors.show_score"
                        hint="赛中只显示本人成绩；公布后展示完整排名并可导出 CSV。"
                    >
                        <Select
                            name="show_score"
                            :model-value="String(round?.show_score ?? 1)"
                            :options="showScoreOptions"
                        />
                    </Field>

                    <div class="grid gap-4 sm:grid-cols-2">
                        <Field
                            label="阅读权限（read_force）"
                            :error="errors.read_force"
                            hint="0 表示公开；用户阅读权限不低于该值才能看到本场。"
                        >
                            <Input name="read_force" type="number" :model-value="round?.read_force ?? 0" />
                        </Field>
                        <Field
                            label="用户组（group_id）"
                            :error="errors.group_id"
                            hint="0 表示不限分组；否则只有该组及其子组可见。"
                        >
                            <Input name="group_id" type="number" :model-value="round?.group_id ?? 0" />
                        </Field>
                    </div>

                    <div class="space-y-1.5">
                        <p class="field-label">比赛说明</p>
                        <p class="field-hint">
                            支持 Markdown（历史 HTML 仍可显示），显示在比赛页正文；留空则显示默认文案。
                        </p>
                        <MarkdownEditor v-model="intro" name="intro" />
                    </div>
                </div>
                <template #footer>
                    <Link href="/contests" class="btn btn-secondary">取消</Link>
                    <Button type="submit" variant="primary" :loading="processing">保存</Button>
                </template>
            </Card>
        </Form>
    </AppLayout>
</template>
