<script setup lang="ts">
import { Form } from '@inertiajs/vue3';
import { computed } from 'vue';
import AppLayout from '../../layouts/AppLayout.vue';
import Alert from '../../components/ui/Alert.vue';
import Badge from '../../components/ui/Badge.vue';
import Button from '../../components/ui/Button.vue';
import Card from '../../components/ui/Card.vue';
import EmptyState from '../../components/ui/EmptyState.vue';
import Field from '../../components/ui/Field.vue';
import Input from '../../components/ui/Input.vue';
import PageHeader from '../../components/ui/PageHeader.vue';

const props = defineProps<{ count: number; orphans: number; orphanFiles: string[] }>();

const preview = computed(() => props.orphanFiles.slice(0, 50));
const hiddenCount = computed(() => Math.max(0, props.orphanFiles.length - preview.value.length));
</script>

<template>
    <AppLayout>
        <PageHeader
            title="清理孤儿源码"
            eyebrow="Admin · Maintenance"
            description="只删除源码目录里找不到对应提交记录的文件；不会删除任何提交、用户或题目。"
        >
            <template #meta>
                <div class="mt-2 flex flex-wrap items-center gap-2">
                    <Badge variant="neutral">提交记录 {{ count }} 条</Badge>
                    <Badge :variant="orphans ? 'warn' : 'success'" :dot="Boolean(orphans)">
                        {{ orphans ? orphans + ' 个孤儿文件' : '没有孤儿文件' }}
                    </Badge>
                </div>
            </template>
        </PageHeader>

        <div class="space-y-6">
            <div class="grid gap-4 sm:max-w-2xl sm:grid-cols-2">
                <Card title="提交记录" description="数据库中的 submission 行数，本操作不会改动它。">
                    <p class="tnum text-2xl font-semibold">{{ count }}</p>
                </Card>
                <Card title="孤儿文件" description="源码目录里没有对应提交记录的文件。">
                    <p class="tnum text-2xl font-semibold">{{ orphans }}</p>
                </Card>
            </div>

            <Alert variant="warn" title="操作不可撤销">
                清理前建议先下载数据库备份（<a href="/admin/backup" class="text-accent hover:underline">/admin/backup</a
                >），
                并确认这些文件都是历史残留。清理只影响磁盘上的源码文件。
            </Alert>

            <Card title="待清理文件" :description="orphans ? '最多预览前 50 个' : undefined" padding="none">
                <ul v-if="preview.length" class="max-h-72 divide-y divide-line overflow-auto">
                    <li v-for="file in preview" :key="file" class="flex items-center gap-2 px-4 py-2 text-xs">
                        <code class="truncate">{{ file }}</code>
                    </li>
                </ul>
                <EmptyState
                    v-else
                    title="源码目录是干净的"
                    description="没有找到孤立源码文件，不需要清理。"
                    icon="check-circle"
                />
                <p v-if="hiddenCount" class="border-t border-line px-4 py-2 text-xs text-faint">
                    另有 {{ hiddenCount }} 个文件未列出，清理时会一并处理。
                </p>
            </Card>

            <Form
                action="/admin/clear-records"
                method="post"
                class="max-w-2xl space-y-4"
                v-slot="{ errors, processing }"
            >
                <Card title="确认清理" description="需要输入 CLEAR 才能提交；提交后立即删除文件。">
                    <div class="space-y-4">
                        <Field label="确认文本" required :error="errors.confirm" hint="区分大小写，输入 CLEAR。">
                            <Input name="confirm" required autocomplete="off" placeholder="CLEAR" />
                        </Field>
                        <p v-if="!orphans" class="text-xs text-faint">当前没有孤儿文件，提交不会产生任何改动。</p>
                    </div>
                    <template #footer>
                        <Button type="submit" variant="danger" :loading="processing">清理孤儿文件</Button>
                    </template>
                </Card>
            </Form>
        </div>
    </AppLayout>
</template>
