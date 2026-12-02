<script setup lang="ts">
import { Form, Link } from '@inertiajs/vue3';
import AppLayout from '../../layouts/AppLayout.vue';
import Alert from '../../components/ui/Alert.vue';
import Button from '../../components/ui/Button.vue';
import Card from '../../components/ui/Card.vue';
import Field from '../../components/ui/Field.vue';
import Input from '../../components/ui/Input.vue';
import PageHeader from '../../components/ui/PageHeader.vue';

defineProps<{
    step: string;
    username: string;
    question: string;
}>();
</script>

<template>
    <AppLayout>
        <div class="mx-auto w-full max-w-[420px] py-10">
            <PageHeader
                title="找回密码"
                :description="step === 'answer' ? '第二步：回答提示问题并设置新密码。' : '第一步：输入用户名查询提示问题。'"
                :eyebrow="step === 'answer' ? '找回密码 · 2 / 2' : '找回密码 · 1 / 2'"
            />

            <Card>
                <Form
                    v-if="step !== 'answer'"
                    action="/password/forgot"
                    method="post"
                    class="space-y-4"
                    v-slot="{ errors, processing }"
                >
                    <Field label="用户名" :error="errors.username" required>
                        <Input name="username" autocomplete="username" required />
                    </Field>
                    <Button type="submit" variant="primary" block :loading="processing">下一步</Button>
                </Form>

                <Form
                    v-else
                    action="/password/reset"
                    method="post"
                    class="space-y-4"
                    v-slot="{ errors, processing }"
                >
                    <input type="hidden" name="username" :value="username" />
                    <Alert variant="info" title="提示问题">
                        <p>{{ question }}</p>
                        <p class="mt-1 text-xs text-muted">正在为账号 {{ username }} 重置密码。</p>
                    </Alert>
                    <Field label="问题答案" :error="errors.answer" required>
                        <Input name="answer" autocomplete="off" required />
                    </Field>
                    <Field label="新密码" :error="errors.password" hint="4–24 位，建议混合字母与数字。" required>
                        <Input name="password" type="password" autocomplete="new-password" required />
                    </Field>
                    <Field label="确认新密码" :error="errors.password_confirmation" required>
                        <Input name="password_confirmation" type="password" autocomplete="new-password" required />
                    </Field>
                    <Button type="submit" variant="primary" block :loading="processing">重置密码</Button>
                </Form>
            </Card>

            <p class="mt-4 text-center text-sm">
                <Link href="/login" class="text-accent hover:underline">返回登录</Link>
            </p>
        </div>
    </AppLayout>
</template>
