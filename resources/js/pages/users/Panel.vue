<script setup lang="ts">
import { Form } from '@inertiajs/vue3';
import AppLayout from '../../layouts/AppLayout.vue';
import Button from '../../components/ui/Button.vue';
import Card from '../../components/ui/Card.vue';
import Field from '../../components/ui/Field.vue';
import Gravatar from '../../components/Gravatar.vue';
import Input from '../../components/ui/Input.vue';
import PageHeader from '../../components/ui/PageHeader.vue';
import Select from '../../components/ui/Select.vue';
import Textarea from '../../components/ui/Textarea.vue';

const props = defineProps<{
    user: {
        id: number;
        username: string;
        name: string;
        email: string;
        real_name?: string | null;
        memo?: string | null;
        user_style?: string | null;
        wallpaper?: string | null;
        navbar_dark?: boolean;
        registered_at?: number | null;
        password_tip?: string | null;
    };
}>();

const styleOptions = [
    { label: '青绿（默认）', value: 'teal' },
    { label: '深色', value: 'dark' },
    { label: '蓝色', value: 'blue' },
    { label: '经典', value: 'classic' },
];

const registeredAt = props.user.registered_at ? new Date(props.user.registered_at * 1000).toLocaleString() : '';
</script>

<template>
    <AppLayout>
        <PageHeader
            title="设置"
            eyebrow="Settings"
            :description="'修改个人资料、界面外观与密码。登录用户名 @' + user.username + ' 不可更改。'"
        />

        <div class="max-w-2xl space-y-6">
            <Form
                action="/settings"
                method="post"
                enctype="multipart/form-data"
                class="space-y-4"
                v-slot="{ errors, processing }"
            >
                <Card
                    title="基本资料"
                    description="昵称、邮箱与介绍的内容会公开展示；真实姓名只对有用户查看权限的人可见。"
                >
                    <div class="space-y-4">
                        <div class="flex items-center gap-3">
                            <Gravatar :email="user.email" :size="48" />
                            <p class="text-xs text-muted">头像由邮箱对应的 Cravatar（Gravatar 镜像）生成。</p>
                        </div>
                        <Field label="昵称" required :error="errors.name" hint="显示在提交、评论与排名里。">
                            <Input name="name" :model-value="user.name" required autocomplete="nickname" />
                        </Field>
                        <Field label="邮箱" required :error="errors.email" hint="用于生成头像与通知；不会公开展示。">
                            <Input name="email" type="email" :model-value="user.email" required autocomplete="email" />
                        </Field>
                        <Field label="真实姓名" :error="errors.real_name" hint="可选；用于校内身份核对。">
                            <Input name="real_name" :model-value="user.real_name ?? ''" autocomplete="name" />
                        </Field>
                        <Field label="个人介绍" :error="errors.memo" hint="支持多行纯文本，最多 200 字。">
                            <Textarea name="memo" :rows="5" :model-value="user.memo ?? ''" />
                        </Field>
                    </div>
                </Card>

                <Card title="外观与壁纸" description="主题写回服务端账号；顶栏的日夜切换只改本机偏好。">
                    <div class="space-y-4">
                        <Field
                            label="主题"
                            :error="errors.user_style"
                            hint="蓝色与经典只替换强调色，布局和中性色保持一致。"
                        >
                            <Select
                                name="user_style"
                                :model-value="user.user_style ?? 'teal'"
                                :options="styleOptions"
                            />
                        </Field>
                        <div class="space-y-1.5">
                            <label class="flex items-center gap-2 text-sm">
                                <input type="checkbox" name="navbar_dark" value="1" :checked="user.navbar_dark" />
                                深色顶栏
                            </label>
                            <p class="text-xs text-faint">只影响页面顶部导航的底色，不改变其他区域。</p>
                        </div>
                        <Field
                            id="wallpaper-file"
                            label="壁纸"
                            :error="errors.wallpaper_file"
                            hint="PNG / JPG / WebP / GIF；作为页面底纹，建议使用低对比度图片。"
                        >
                            <input
                                id="wallpaper-file"
                                type="file"
                                name="wallpaper_file"
                                accept="image/*"
                                class="input block w-full"
                            />
                        </Field>
                        <div v-if="user.wallpaper" class="flex items-center gap-3">
                            <img
                                :src="user.wallpaper"
                                alt="当前壁纸预览"
                                class="h-20 w-32 rounded-cogs border border-line object-cover"
                            />
                            <p class="text-xs text-faint">当前壁纸；上传新文件会覆盖它。</p>
                        </div>
                    </div>
                    <template #footer>
                        <Button type="submit" variant="primary" :loading="processing">保存设置</Button>
                    </template>
                </Card>
            </Form>

            <Form action="/settings/password" method="post" class="space-y-4" v-slot="{ errors, processing }">
                <Card title="修改密码" description="需要验证当前密码；修改后其他设备需要重新登录。">
                    <div class="space-y-4">
                        <Field label="当前密码" required :error="errors.current_password">
                            <Input name="current_password" type="password" required autocomplete="current-password" />
                        </Field>
                        <Field label="新密码" required :error="errors.password" hint="至少 8 位；不要与其他站点复用。">
                            <Input name="password" type="password" required autocomplete="new-password" />
                        </Field>
                        <Field label="重复新密码" required :error="errors.password_confirmation">
                            <Input name="password_confirmation" type="password" required autocomplete="new-password" />
                        </Field>
                    </div>
                    <template #footer>
                        <Button type="submit" variant="secondary" :loading="processing">更新密码</Button>
                    </template>
                </Card>
            </Form>

            <Form action="/settings/security" method="post" class="space-y-4" v-slot="{ errors, processing }">
                <Card title="找回密码提示" description="忘记密码时，系统会用提示问题核对身份。">
                    <div class="space-y-4">
                        <p class="text-sm text-muted">
                            当前提示问题：<span class="text-ink">{{ user.password_tip || '未设置' }}</span>
                        </p>
                        <Field label="新提示问题" :error="errors.password_tip" hint="例如：我的第一台评测机型号？">
                            <Input name="password_tip" autocomplete="off" />
                        </Field>
                        <Field
                            label="提示问题答案"
                            :error="errors.password_tip_answer"
                            hint="保存后不会明文展示，请牢记。"
                        >
                            <Input name="password_tip_answer" autocomplete="off" />
                        </Field>
                        <Field
                            label="当前密码"
                            required
                            :error="errors.current_password"
                            hint="保存提示前需要验证当前密码。"
                        >
                            <Input name="current_password" type="password" required autocomplete="current-password" />
                        </Field>
                    </div>
                    <template #footer>
                        <Button type="submit" variant="secondary" :loading="processing">保存提示</Button>
                    </template>
                </Card>
            </Form>

            <p v-if="registeredAt" class="text-xs text-faint">注册时间：{{ registeredAt }}</p>
        </div>
    </AppLayout>
</template>
