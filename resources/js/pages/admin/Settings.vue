<script setup lang="ts">
import { Form } from '@inertiajs/vue3';
import { computed, ref } from 'vue';
import AppLayout from '../../layouts/AppLayout.vue';
import Alert from '../../components/ui/Alert.vue';
import Badge from '../../components/ui/Badge.vue';
import Button from '../../components/ui/Button.vue';
import Card from '../../components/ui/Card.vue';
import EmptyState from '../../components/ui/EmptyState.vue';
import Field from '../../components/ui/Field.vue';
import Input from '../../components/ui/Input.vue';
import PageHeader from '../../components/ui/PageHeader.vue';
import Textarea from '../../components/ui/Textarea.vue';

type SettingRow = { id: number; name: string; value?: string | null };

const props = defineProps<{ settings: SettingRow[] }>();

const keyword = ref('');

const filtered = computed(() => {
    const query = keyword.value.trim().toLowerCase();
    if (!query) return props.settings;
    return props.settings.filter((setting) => setting.name.toLowerCase().includes(query));
});
</script>

<template>
    <AppLayout>
        <PageHeader
            title="参数设置"
            eyebrow="Admin · Settings"
            description="参数以名称为键存储在 settings 表，保存后立即生效。数值型参数请填写整数。"
        >
            <template #meta>
                <div class="mt-2 flex flex-wrap items-center gap-2">
                    <Badge variant="neutral">共 {{ settings.length }} 项</Badge>
                    <Badge v-if="keyword" variant="outline">匹配 {{ filtered.length }} 项</Badge>
                </div>
            </template>
        </PageHeader>

        <div class="space-y-4">
            <Alert variant="warn" title="修改前请确认含义">
                这些参数直接影响全站行为（每页条数、榜单条数等）。修错可能导致页面异常，可先用「下载数据库备份」留一份快照。
            </Alert>

            <Field label="筛选参数" class="min-w-0">
                <Input v-model="keyword" type="search" placeholder="按参数名过滤，例如 pagesize" autocomplete="off" />
            </Field>

            <Card padding="none">
                <div v-if="filtered.length" class="divide-y divide-line">
                    <div v-for="setting in filtered" :key="setting.id" class="px-4 py-4">
                        <Form
                            :action="'/admin/settings/' + setting.id"
                            method="post"
                            class="space-y-3"
                            v-slot="{ errors, processing }"
                        >
                            <Field :label="setting.name" :error="errors.value">
                                <Textarea name="value" :rows="2" :model-value="setting.value ?? ''" />
                            </Field>
                            <div class="flex justify-end">
                                <Button type="submit" variant="secondary" size="sm" :loading="processing">保存</Button>
                            </div>
                        </Form>
                    </div>
                </div>
                <EmptyState
                    v-else
                    title="没有匹配的参数"
                    description="清空筛选查看全部参数；参数由后端 settings 表提供，需要新增时应先在数据库写入。"
                />
            </Card>
        </div>
    </AppLayout>
</template>
