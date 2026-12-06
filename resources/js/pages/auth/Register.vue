<script setup lang="ts">
import { Form, Link } from '@inertiajs/vue3';
import AppLayout from '../../layouts/AppLayout.vue';
import Button from '../../components/ui/Button.vue';
import Card from '../../components/ui/Card.vue';
import Field from '../../components/ui/Field.vue';
import Input from '../../components/ui/Input.vue';
import MarkdownView from '../../components/MarkdownView.vue';
import PageHeader from '../../components/ui/PageHeader.vue';
import Textarea from '../../components/ui/Textarea.vue';

defineProps<{
    accept: boolean;
    eula: string;
    captcha: string;
}>();
</script>

<template>
    <AppLayout>
        <div class="mx-auto w-full max-w-[420px] py-10">
            <PageHeader
                :title="accept ? '填写注册信息' : '注册协议'"
                :description="accept ? '第二步：填写账号资料，带 * 的字段为必填。' : '第一步：阅读并同意注册协议。'"
                :eyebrow="`注册 · ${accept ? '2 / 2' : '1 / 2'}`"
            />

            <template v-if="!accept">
                <Card>
                    <MarkdownView
                        class="max-h-[26rem] overflow-y-auto pr-1"
                        :source="eula || '请阅读并同意注册协议。'"
                    />
                    <template #footer>
                        <Link href="/register?accept=1" class="btn btn-primary">同意并继续</Link>
                        <Link href="/" class="btn btn-secondary">拒绝</Link>
                    </template>
                </Card>
            </template>

            <Form v-else action="/register" method="post" class="space-y-4" v-slot="{ errors, processing }">
                <input type="hidden" name="accept" value="1" />

                <Card title="账号信息">
                    <div class="space-y-4">
                        <Field
                            label="用户名称"
                            :error="errors.username"
                            hint="3–24 位，小写字母开头，可含数字、下划线和连字符。"
                            required
                        >
                            <Input name="username" autocomplete="username" maxlength="24" required />
                        </Field>
                        <Field label="用户昵称" :error="errors.name" hint="显示在排名与评论中。" required>
                            <Input name="name" autocomplete="nickname" maxlength="20" required />
                        </Field>
                        <Field label="电子邮件" :error="errors.email" hint="用于头像与通知，注册后不可随意更改。">
                            <Input name="email" type="email" autocomplete="email" required />
                        </Field>
                    </div>
                </Card>

                <Card title="个人资料" description="以下字段均可留空，之后可在设置中补充。">
                    <div class="space-y-4">
                        <Field label="真实姓名" :error="errors.real_name">
                            <Input name="real_name" maxlength="8" autocomplete="name" />
                        </Field>
                        <Field
                            label="提示问题"
                            :error="errors.password_tip"
                            hint="忘记密码时用于验证身份，最多 64 个字符。"
                        >
                            <Input name="password_tip" maxlength="64" />
                        </Field>
                        <Field label="问题答案" :error="errors.password_tip_answer">
                            <Input name="password_tip_answer" maxlength="64" />
                        </Field>
                        <Field label="个人介绍" :error="errors.memo">
                            <Textarea name="memo" :rows="3" maxlength="200" />
                        </Field>
                    </div>
                </Card>

                <Card title="安全设置">
                    <div class="space-y-4">
                        <Field label="密码" :error="errors.password" hint="4–24 位，建议混合字母与数字。" required>
                            <Input name="password" type="password" autocomplete="new-password" required />
                        </Field>
                        <Field label="重复密码" :error="errors.password_confirmation" required>
                            <Input name="password_confirmation" type="password" autocomplete="new-password" required />
                        </Field>
                    </div>
                </Card>

                <Card title="验证码" description="请计算下面的算式，结果用于确认你是真人。">
                    <div class="space-y-3">
                        <p
                            class="rounded-cogs border border-line bg-surface-2 px-3 py-2 font-mono text-sm tracking-wider"
                        >
                            {{ captcha }}
                        </p>
                        <Field label="验证码答案" :error="errors.captcha" required>
                            <Input name="captcha" inputmode="numeric" autocomplete="off" required />
                        </Field>
                    </div>
                </Card>

                <Button type="submit" variant="primary" block :loading="processing">注册</Button>
            </Form>

            <p class="mt-4 text-center text-sm text-muted">
                已有账号？<Link href="/login" class="text-accent hover:underline">登录</Link>
            </p>
        </div>
    </AppLayout>
</template>
