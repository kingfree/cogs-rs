<script setup lang="ts">
import { Form, Link } from '@inertiajs/vue3';
import AppLayout from '../../layouts/AppLayout.vue';
import Button from '../../components/ui/Button.vue';
import Card from '../../components/ui/Card.vue';
import Field from '../../components/ui/Field.vue';
import Input from '../../components/ui/Input.vue';
import PageHeader from '../../components/ui/PageHeader.vue';
</script>

<template>
    <AppLayout>
        <div class="mx-auto w-full max-w-[420px] py-10">
            <PageHeader title="登录" description="使用 COGS 账号继续" eyebrow="账号" />
            <Card>
                <Form action="/login" method="post" class="space-y-4" v-slot="{ errors, processing }">
                    <Field label="用户名" :error="errors.username" required>
                        <Input name="username" autocomplete="username" required />
                    </Field>
                    <Field label="密码" :error="errors.password" required>
                        <Input name="password" type="password" autocomplete="current-password" required />
                    </Field>
                    <label for="remember" class="flex items-center gap-2 text-sm text-muted">
                        <input id="remember" name="remember" type="checkbox" value="1" />
                        记住我
                    </label>
                    <Button type="submit" variant="primary" block :loading="processing">登录</Button>
                </Form>
                <template #footer>
                    <div class="flex w-full flex-wrap items-center justify-between gap-2 text-sm">
                        <Link href="/register" class="text-accent hover:underline">注册账号</Link>
                        <Link href="/password/forgot" class="text-accent hover:underline">忘记密码</Link>
                    </div>
                </template>
            </Card>
            <p class="mt-4 text-center text-xs text-faint">
                本地调试：任意导入用户的密码可用 <code>cogs</code>，也兼容原 MD5。
            </p>
        </div>
    </AppLayout>
</template>
