<script setup lang="ts">
import { Form, Link } from '@inertiajs/vue3';
import { ref } from 'vue';
import AppLayout from '../../layouts/AppLayout.vue';
import Alert from '../../components/ui/Alert.vue';
import Button from '../../components/ui/Button.vue';
import Card from '../../components/ui/Card.vue';
import Field from '../../components/ui/Field.vue';
import Input from '../../components/ui/Input.vue';
import PageHeader from '../../components/ui/PageHeader.vue';
import Select from '../../components/ui/Select.vue';

const props = defineProps<{
    user: {
        id: number;
        username: string;
        name: string;
        email: string;
        real_name?: string | null;
        memo?: string | null;
        read_force: number;
        group_id: number;
        is_admin: boolean;
        registered_at?: number | null;
    };
    groups: { id: number; name: string }[];
}>();

const reset = ref(false);
const groupOptions = props.groups.map((group) => ({ label: group.name, value: String(group.id) }));
</script>

<template>
    <AppLayout>
        <PageHeader :title="`编辑用户 ${user.username}`" description="UID 与用户名不可更改；重置密码会把密码改为调试口令 cogs。">
            <template #actions>
                <Link :href="`/users/${user.id}`" class="btn btn-secondary">返回用户</Link>
            </template>
        </PageHeader>

        <div class="grid gap-6 lg:grid-cols-[minmax(0,1fr)_320px]">
            <Card title="资料">
                <Form :action="`/admin/users/${user.id}`" method="post" class="space-y-4" v-slot="{ errors }">
                    <Field label="昵称" :error="errors.name" required>
                        <Input name="name" :model-value="user.name" required />
                    </Field>
                    <Field label="邮箱" :error="errors.email" required>
                        <Input name="email" type="email" :model-value="user.email" required />
                    </Field>
                    <Field label="真实姓名" :error="errors.real_name">
                        <Input name="real_name" :model-value="user.real_name ?? ''" />
                    </Field>
                    <Field label="个人介绍">
                        <textarea name="memo" rows="4" class="textarea">{{ user.memo ?? '' }}</textarea>
                    </Field>
                    <div class="grid gap-4 sm:grid-cols-2">
                        <Field label="阅读权限" hint="0 表示公开">
                            <Input name="read_force" type="number" :model-value="user.read_force" />
                        </Field>
                        <Field label="用户分组">
                            <Select name="group_id" :model-value="String(user.group_id)" :options="groupOptions" />
                        </Field>
                    </div>
                    <label class="flex items-center gap-2 text-sm">
                        <input v-model="reset" type="checkbox" name="reset_password" value="1" />
                        重置密码为 cogs
                    </label>
                    <div class="flex gap-2">
                        <Button type="submit" variant="primary">保存资料</Button>
                    </div>
                </Form>
            </Card>

            <Card title="账号信息" padding="sm">
                <dl class="space-y-2 text-sm">
                    <div class="flex justify-between"><dt class="text-muted">UID</dt><dd>{{ user.id }}</dd></div>
                    <div class="flex justify-between"><dt class="text-muted">用户名</dt><dd>{{ user.username }}</dd></div>
                    <div class="flex justify-between"><dt class="text-muted">管理员</dt><dd>{{ user.is_admin ? '是' : '否' }}</dd></div>
                    <div v-if="user.registered_at" class="flex justify-between">
                        <dt class="text-muted">注册时间</dt>
                        <dd>{{ new Date(user.registered_at * 1000).toLocaleDateString() }}</dd>
                    </div>
                </dl>
                <Alert class="mt-4" variant="warn" title="删除用户">
                    删除后其提交与评论会保留为历史记录（作者显示为空）。
                </Alert>
                <Form :action="`/admin/users/${user.id}/delete`" method="post" class="mt-3">
                    <Button type="submit" variant="danger" size="sm">删除该用户</Button>
                </Form>
            </Card>
        </div>
    </AppLayout>
</template>
