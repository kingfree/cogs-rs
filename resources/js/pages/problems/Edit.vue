<script setup lang="ts">
import { Form, Link } from '@inertiajs/vue3';
import { computed, ref } from 'vue';
import MarkdownEditor from '../../components/MarkdownEditor.vue';
import AppLayout from '../../layouts/AppLayout.vue';
import Alert from '../../components/ui/Alert.vue';
import Button from '../../components/ui/Button.vue';
import Card from '../../components/ui/Card.vue';
import Field from '../../components/ui/Field.vue';
import Icon from '../../components/ui/Icon.vue';
import Input from '../../components/ui/Input.vue';
import PageHeader from '../../components/ui/PageHeader.vue';
import Select from '../../components/ui/Select.vue';

type Category = { id: number; name: string };

const props = defineProps<{
    problem?: {
        id: number;
        name: string;
        filename: string;
        detail?: string | null;
        time_limit: number;
        memory_limit?: number | null;
        difficulty: number;
        plugin: number;
        read_force: number;
        submittable: boolean;
        group_id?: number;
        data_count?: number;
    } | null;
    categories: Category[];
    selected: number[];
}>();

const action = props.problem ? `/problems/${props.problem.id}` : '/problems';
const checked = ref<number[]>([...props.selected]);
const categoriesValue = computed(() => checked.value.join(','));

const name = ref(props.problem?.name ?? '');
const filename = ref(props.problem?.filename ?? '');
const timeLimit = ref(String(props.problem?.time_limit ?? 1000));
const memoryLimit = ref(props.problem?.memory_limit == null ? '128' : String(props.problem.memory_limit));
const difficulty = ref(String(props.problem?.difficulty ?? 1));
const plugin = ref(String(props.problem?.plugin ?? 1));
const readForce = ref(String(props.problem?.read_force ?? 0));
const groupId = ref(String(props.problem?.group_id ?? 0));
const dataCount = ref(String(props.problem?.data_count ?? 0));
const submittable = ref(Boolean(props.problem?.submittable));
const detail = ref(props.problem?.detail ?? '');

const pluginOptions = [
    { label: '1 简单对比', value: '1' },
    { label: '2 逐字节对比', value: '2' },
    { label: '0 评测插件', value: '0' },
    { label: '3 提交答案 + 评测插件', value: '3' },
    { label: '4 提交答案 + 简单对比', value: '4' },
];

function toggle(id: number) {
    checked.value = checked.value.includes(id) ? checked.value.filter((value) => value !== id) : [...checked.value, id];
}
</script>

<template>
    <AppLayout>
        <PageHeader
            :title="problem ? '修改题目' : '新建题目'"
            :description="problem ? `P${problem.id} · ${problem.filename}` : '填写题面与评测参数，保存后进入审核。'"
            :eyebrow="problem ? '编辑' : '新建'"
        >
            <template #actions>
                <Link v-if="problem" :href="`/problems/${problem.id}/export.xml`" class="btn btn-secondary">
                    <Icon name="external" :size="15" />
                    导出 XML
                </Link>
                <Link :href="problem ? `/problems/${problem.id}` : '/problems'" class="btn btn-ghost">
                    {{ problem ? '查看题目' : '返回题库' }}
                </Link>
            </template>
        </PageHeader>

        <Form :action="action" method="post" class="max-w-2xl space-y-4" v-slot="{ errors, processing }">
            <input type="hidden" name="categories" :value="categoriesValue" />

            <Card title="基本信息">
                <div class="space-y-4">
                    <Field label="题目标题" :error="errors.name" required>
                        <Input v-model="name" name="name" maxlength="120" required />
                    </Field>
                    <Field
                        label="文件名"
                        :error="errors.filename"
                        hint="全站唯一，测试数据目录使用该名称（.in / .out）。"
                        required
                    >
                        <Input v-model="filename" name="filename" maxlength="64" required />
                    </Field>
                    <Alert v-if="!problem" variant="info">
                        新建题目默认待审核：管理员通过后才会在题库中开放提交。
                    </Alert>
                </div>
            </Card>

            <Card title="题面" description="支持 Markdown 与 LaTeX 公式（$…$ / $$…$$），建议在题面中说明输入输出格式。">
                <div class="space-y-1.5" role="group" aria-labelledby="detail-label">
                    <p id="detail-label" class="field-label">题面（Markdown）</p>
                    <MarkdownEditor v-model="detail" name="detail" />
                </div>
            </Card>

            <Card title="评测设置">
                <div class="grid gap-4 sm:grid-cols-2">
                    <Field label="时间限制" :error="errors.time_limit" hint="单位毫秒，例如 1000。">
                        <Input v-model="timeLimit" name="time_limit" type="number" min="1" />
                    </Field>
                    <Field label="内存限制" :error="errors.memory_limit" hint="单位 MB。">
                        <Input v-model="memoryLimit" name="memory_limit" type="number" min="1" />
                    </Field>
                    <Field label="难度" :error="errors.difficulty" hint="1–10，数值越大越难。">
                        <Input v-model="difficulty" name="difficulty" type="number" min="1" max="10" />
                    </Field>
                    <Field label="评测插件" :error="errors.plugin">
                        <Select v-model="plugin" name="plugin" :options="pluginOptions" />
                    </Field>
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
                    <Field label="测试点数量" :error="errors.data_count" hint="用于评测展示与校验。">
                        <Input v-model="dataCount" name="data_count" type="number" min="0" />
                    </Field>
                    <div class="space-y-2 self-end">
                        <label for="submittable" class="flex items-center gap-2 text-sm">
                            <input
                                id="submittable"
                                v-model="submittable"
                                type="checkbox"
                                name="submittable"
                                value="1"
                            />
                            开放提交
                        </label>
                        <p class="field-hint">仅管理员可修改；未开放的题目仍可编辑与审核。</p>
                    </div>
                </div>
            </Card>

            <Card title="分类" description="分类用于题库筛选，可多选。">
                <fieldset class="min-w-0">
                    <legend class="sr-only">题目分类</legend>
                    <div
                        class="flex max-h-52 flex-wrap gap-2 overflow-y-auto rounded-cogs border border-line bg-surface-2/50 p-3"
                    >
                        <label
                            v-for="category in categories"
                            :key="category.id"
                            class="inline-flex items-center gap-1.5 rounded-cogs border border-line bg-surface px-2 py-1 text-xs"
                        >
                            <input
                                type="checkbox"
                                :checked="checked.includes(category.id)"
                                @change="toggle(category.id)"
                            />
                            {{ category.name }}
                        </label>
                        <p v-if="!categories.length" class="text-xs text-muted">还没有分类，管理员可在后台创建。</p>
                    </div>
                </fieldset>
            </Card>

            <div class="flex flex-wrap items-center gap-2">
                <Button type="submit" variant="primary" :loading="processing">保存题目</Button>
                <Link :href="problem ? `/problems/${problem.id}` : '/problems'" class="btn btn-secondary">取消</Link>
            </div>
        </Form>
    </AppLayout>
</template>
