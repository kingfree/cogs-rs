<script setup lang="ts">
import { Form, Link } from '@inertiajs/vue3';
import { ref } from 'vue';
import AppLayout from '../../layouts/AppLayout.vue';
import Alert from '../../components/ui/Alert.vue';
import Button from '../../components/ui/Button.vue';
import Card from '../../components/ui/Card.vue';
import Field from '../../components/ui/Field.vue';
import PageHeader from '../../components/ui/PageHeader.vue';
import Textarea from '../../components/ui/Textarea.vue';

const xml = ref('');
</script>

<template>
    <AppLayout>
        <PageHeader
            title="导入题目 XML"
            description="上传文件或直接粘贴 XML，一次可导入多道题目。"
            eyebrow="导入"
        >
            <template #actions>
                <Link href="/problems" class="btn btn-ghost">返回题库</Link>
            </template>
        </PageHeader>

        <Form
            action="/problems/import"
            method="post"
            enctype="multipart/form-data"
            class="max-w-2xl space-y-4"
            v-slot="{ errors, processing }"
        >
            <Card title="XML 来源" description="文件与粘贴内容二选一，粘贴内容优先。">
                <div class="space-y-5">
                    <Field label="XML 文件" id="import-file" :error="errors.file" hint="支持 .xml 文件，编码为 UTF-8。">
                        <input
                            id="import-file"
                            type="file"
                            name="file"
                            accept=".xml,text/xml"
                            class="input"
                            aria-describedby="import-file-hint"
                        />
                    </Field>
                    <div class="flex items-center gap-3" aria-hidden="true">
                        <span class="h-px flex-1 bg-line" />
                        <span class="text-[11px] uppercase tracking-widest text-faint">或</span>
                        <span class="h-px flex-1 bg-line" />
                    </div>
                    <Field
                        label="粘贴 XML 内容"
                        :error="errors.xml"
                        hint="优先级高于上传文件；未提供 problem / item 节点时会报错。"
                    >
                        <Textarea
                            v-model="xml"
                            name="xml"
                            :rows="14"
                            class="font-mono text-xs"
                            placeholder="<cogs><problem>...</problem></cogs>"
                        />
                    </Field>
                </div>
            </Card>

            <Alert variant="info" title="可导入的字段">
                每个 <code>&lt;problem&gt;</code> 可包含 <code>name</code>、<code>filename</code>、
                <code>timelimit</code>、<code>memorylimit</code>、<code>difficulty</code>、
                <code>plugin</code>、<code>readforce</code> 与 <code>detail</code>；缺少 filename 时会自动生成。
            </Alert>

            <div class="flex flex-wrap items-center gap-2">
                <Button type="submit" variant="primary" :loading="processing">开始导入</Button>
                <Link href="/problems" class="btn btn-secondary">取消</Link>
            </div>
        </Form>
    </AppLayout>
</template>
